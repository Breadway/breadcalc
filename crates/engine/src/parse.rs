//! Turns what was typed into a tree.

use crate::{
    lex::{Kind, Token},
    num::{Num, Res, fail},
};

const DEEPEST: usize = 150;

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Num(Num),
    Name(String),
    Call(String, Vec<Node>),
    Not(Box<Node>),
    Minus(Box<Node>),
    Percent(Box<Node>),
    Two(&'static str, Box<Node>, Box<Node>),
}

pub enum Meaning {
    Value,
    Function,
    Unknown,
}

pub struct Parser<'a> {
    pub tokens: &'a [Token],
    pub meaning: &'a dyn Fn(&str) -> Meaning,
    at: usize,
    depth: usize,
    /// How many `|` are open.
    bars: usize,
}

fn two(sign: &'static str, a: Node, b: Node) -> Node {
    Node::Two(sign, Box::new(a), Box::new(b))
}

fn call(name: &str, of: Node) -> Node {
    Node::Call(name.into(), vec![of])
}

fn whole(n: i64) -> Node {
    Node::Num(n.into())
}

/// Weakest first. All of them go from left to right.
const LEVELS: &[&[&str]] = &[
    &["or", "nor", "xor", "xnor"],
    &["and", "nand"],
    &["<<", ">>", ">>>"],
    &["+", "-"],
    &["*", "/", "mod"],
];

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token], meaning: &'a dyn Fn(&str) -> Meaning) -> Self {
        Self {
            tokens,
            meaning,
            at: 0,
            depth: 0,
            bars: 0,
        }
    }

    pub fn all(mut self) -> Res<Node> {
        let node = self.level(0)?;
        match self.tokens.get(self.at) {
            None => Ok(node),
            Some(Token {
                kind: Kind::Sign(")"),
                ..
            }) => fail("There is a ) too many"),
            Some(_) => fail("A sign is missing, or is in the wrong place"),
        }
    }

    fn peek(&self) -> Option<&'a Kind> {
        self.tokens.get(self.at).map(|t| &t.kind)
    }

    fn sign(&self) -> Option<&'static str> {
        match self.peek() {
            Some(Kind::Sign(sign)) => Some(sign),
            _ => None,
        }
    }

    fn take(&mut self, sign: &str) -> bool {
        let is = self.sign() == Some(sign);
        self.at += usize::from(is);
        is
    }

    fn level(&mut self, level: usize) -> Res<Node> {
        let Some(signs) = LEVELS.get(level) else {
            return self.unary();
        };
        let mut left = self.level(level + 1)?;
        loop {
            if let Some(sign) = self.sign().filter(|s| signs.contains(s)) {
                self.at += 1;
                left = two(sign, left, self.level(level + 1)?);
            } else if signs.contains(&"*") && self.starts() {
                left = two("*", left, self.power()?);
            } else {
                return Ok(left);
            }
        }
    }

    /// Whether what follows can be multiplied without a sign: `2(3)`, `2x`.
    fn starts(&self) -> bool {
        match self.peek() {
            Some(Kind::Name(_) | Kind::Below(_)) => true,
            // `(2)3`, but not `2 3`.
            Some(Kind::Num(_)) => {
                let before = self.at.checked_sub(1).map(|at| &self.tokens[at].kind);
                matches!(before, Some(Kind::Sign(")" | "]" | "}" | "⌋" | "⌉")))
            }
            Some(Kind::Sign("|")) => self.bars == 0,
            Some(Kind::Sign(sign)) => ["(", "[", "{", "⌊", "⌈", "√", "∛", "∜"].contains(sign),
            _ => false,
        }
    }

    fn unary(&mut self) -> Res<Node> {
        self.deeper(|p| {
            if p.take("-") {
                return Ok(Node::Minus(Box::new(p.unary()?)));
            }
            if p.take("+") {
                return p.unary();
            }
            if p.take("not") {
                return Ok(Node::Not(Box::new(p.unary()?)));
            }
            p.power()
        })
    }

    fn deeper<T>(&mut self, inside: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.depth += 1;
        if self.depth > DEEPEST {
            return fail("This has too many brackets");
        }
        let out = inside(self);
        self.depth -= 1;
        out
    }

    fn power(&mut self) -> Res<Node> {
        let base = self.operand()?;
        let base = self.after(base);
        if !self.take("^") {
            return Ok(base);
        }
        Ok(two("^", base, self.unary()?))
    }

    /// What is written behind a value and belongs to it.
    fn after(&mut self, mut node: Node) -> Node {
        loop {
            node = match self.peek() {
                Some(Kind::Above(n)) => two("^", node, whole(*n)),
                Some(Kind::Sign("!")) => call("factorial", node),
                Some(Kind::Sign("%")) => Node::Percent(Box::new(node)),
                _ => return node,
            };
            self.at += 1;
        }
    }

    /// `xy` as x and y, if both are known.
    fn split(&self, name: &str) -> Option<Vec<String>> {
        let mut parts = Vec::new();
        let mut rest = name;
        while !rest.is_empty() {
            let ends = rest.char_indices().map(|(at, c)| at + c.len_utf8());
            let end = ends
                .rev()
                .find(|end| matches!((self.meaning)(&rest[..*end]), Meaning::Value))?;
            parts.push(rest[..end].to_owned());
            rest = &rest[end..];
        }
        Some(parts)
    }

    fn inside(&mut self, close: &str) -> Res<Node> {
        let node = self.deeper(|p| p.level(0))?;
        // A bracket at the very end may be left out.
        if self.take(close) || (close == ")" && self.peek().is_none()) {
            return Ok(node);
        }
        Err(format!("A {close} is missing"))
    }

    /// What a root or a function without brackets works on.
    fn argument(&mut self) -> Res<Node> {
        if self.take("-") {
            return Ok(Node::Minus(Box::new(self.argument()?)));
        }
        let number = matches!(self.peek(), Some(Kind::Num(_)));
        let mut node = self.deeper(Self::operand)?;
        while let Some(sign @ ("!" | "%")) = self.sign() {
            self.at += 1;
            node = match sign {
                "!" => call("factorial", node),
                _ => Node::Percent(Box::new(node)),
            };
        }
        // sin 2π
        while number
            && let Some(Token {
                kind: Kind::Name(name),
                close: true,
            }) = self.tokens.get(self.at)
            && self.split(name).is_some()
        {
            node = two("*", node, self.operand()?);
        }
        Ok(node)
    }

    fn root(&mut self, degree: i64) -> Res<Node> {
        if degree == 0 {
            return fail("There is no such root");
        }
        Ok(Node::Call("root".into(), vec![self.argument()?, whole(degree)]))
    }

    fn operand(&mut self) -> Res<Node> {
        let Some(kind) = self.peek() else {
            return fail("Something is missing at the end");
        };
        self.at += 1;
        match kind {
            Kind::Num(n) => Ok(Node::Num(n.clone())),
            Kind::Name(name) => self.name(name),
            Kind::Above(degree) | Kind::Below(degree) if self.take("√") => self.root(*degree),
            Kind::Sign("√") => self.root(2),
            Kind::Sign("∛") => self.root(3),
            Kind::Sign("∜") => self.root(4),
            Kind::Sign("(") => {
                let bars = std::mem::take(&mut self.bars);
                let node = self.inside(")");
                self.bars = bars;
                node
            }
            Kind::Sign("[") => Ok(call("round", self.inside("]")?)),
            Kind::Sign("{") => Ok(call("frac", self.inside("}")?)),
            Kind::Sign("⌊") => Ok(call("floor", self.inside("⌋")?)),
            Kind::Sign("⌈") => Ok(call("ceil", self.inside("⌉")?)),
            Kind::Sign("|") => {
                self.bars += 1;
                let node = self.inside("|");
                self.bars -= 1;
                Ok(call("abs", node?))
            }
            _ => fail("A number is missing"),
        }
    }

    fn name(&mut self, name: &str) -> Res<Node> {
        if let Meaning::Function = (self.meaning)(name) {
            return self.function(name);
        }
        let Some(parts) = self.split(name) else {
            // x(3) is a product if x is known, and a function if it is not.
            return Err(match self.sign() {
                Some("(") => format!("There is no function called {name}"),
                _ => format!("{name} is not known"),
            });
        };
        // In e^iπ, all of iπ is above.
        let raised = self.at > 1 && matches!(self.tokens[self.at - 2].kind, Kind::Sign("^"));
        let many = parts.len();
        let mut parts = parts.into_iter().map(Node::Name);
        let first = parts.next().ok_or("A number is missing")?;
        let mut product = first;
        for (n, part) in parts.enumerate() {
            // In xy² only y is squared. In 2^xy both are above.
            let part = if n + 2 == many && !raised {
                self.after(part)
            } else {
                part
            };
            product = two("*", product, part);
        }
        Ok(product)
    }

    fn function(&mut self, name: &str) -> Res<Node> {
        let mut name = name.to_owned();
        let mut raised = None;
        let mut base = None;
        loop {
            match self.peek() {
                Some(Kind::Above(-1)) => name = format!("a{name}"),
                Some(Kind::Above(n)) => raised = Some(*n),
                Some(Kind::Below(n)) => base = Some(*n),
                _ => break,
            }
            self.at += 1;
        }
        if !matches!((self.meaning)(&name), Meaning::Function) {
            return Err(format!("There is no function called {name}"));
        }
        // log2(8)
        if name.eq_ignore_ascii_case("log")
            && let [
                Token {
                    kind: Kind::Num(n),
                    close: true,
                },
                Token {
                    kind: Kind::Sign("("),
                    close: true,
                },
                ..,
            ] = &self.tokens[self.at..]
        {
            base = Some(n.small()?);
            self.at += 1;
        }
        let mut arguments = Vec::new();
        if self.take("(") {
            let bars = std::mem::take(&mut self.bars);
            while !self.take(")") {
                arguments.push(self.deeper(|p| p.level(0))?);
                if self.take(";") || self.take(",") {
                    continue;
                }
                if self.take(")") || self.peek().is_none() {
                    break;
                }
                return fail("A ) is missing");
            }
            self.bars = bars;
        } else {
            arguments.push(self.argument()?);
        }
        if let Some(base) = base {
            if !name.eq_ignore_ascii_case("log") || arguments.len() != 1 {
                return fail("Only log can have a small number below it");
            }
            arguments.push(whole(base));
        }
        let call = Node::Call(name, arguments);
        Ok(match raised {
            Some(n) => two("^", call, whole(n)),
            None => call,
        })
    }
}
