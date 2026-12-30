use super::ScenePropertyValue;

const MAX_CONDITION_LEN: usize = 2048;
const MAX_ARRAY_LEN: usize = 1024;
const MAX_TEXT_LEN: usize = 65_536;
const MAX_NODES: usize = 256;
const MAX_DEPTH: usize = 32;
const MAX_METHOD_ARGS: usize = 2;
const VALUE_MEMBER: &str = "value";
const LENGTH_MEMBER: &str = "length";
const OP_STRICT_EQ: &str = "===";
const OP_STRICT_NE: &str = "!==";
const OP_EQ: &str = "==";
const OP_NE: &str = "!=";
const OP_LE: &str = "<=";
const OP_GE: &str = ">=";
const OP_AND: &str = "&&";
const OP_OR: &str = "||";
const OP_LT: &str = "<";
const OP_GT: &str = ">";
const OP_NOT: &str = "!";
const OP_PLUS: &str = "+";
const OP_MINUS: &str = "-";
const OP_TIMES: &str = "*";
const OP_DIVIDE: &str = "/";
const OP_REMAINDER: &str = "%";
const OP_ASSIGN: &str = "=";
const OP_FILTER: &str = "|";
const OPERATORS: [&str; 18] = [
    OP_STRICT_EQ,
    OP_STRICT_NE,
    OP_EQ,
    OP_NE,
    OP_LE,
    OP_GE,
    OP_AND,
    OP_OR,
    OP_LT,
    OP_GT,
    OP_NOT,
    OP_PLUS,
    OP_MINUS,
    OP_TIMES,
    OP_DIVIDE,
    OP_REMAINDER,
    OP_ASSIGN,
    OP_FILTER,
];
const UNICODE_ESCAPE_LEN: usize = 4;
const ARRAY_SEPARATOR: &str = ",";
const PUNCTUATION: [char; 11] = ['(', ')', '[', ']', '{', '}', ',', ';', ':', '.', '?'];
const JS_NULL: &str = "null";
const JS_UNDEFINED: &str = "undefined";
const JS_ZERO: &str = "0";
const LITERALS: [(&str, Js); 4] = [
    ("true", Js::Bool(true)),
    ("false", Js::Bool(false)),
    (JS_NULL, Js::Null),
    (JS_UNDEFINED, Js::Undefined),
];
const RESERVED: [&str; 2] = ["this", "$locals"];
const UINT32_RANGE: f64 = 4_294_967_296.0;
const JS_HEX: &str = "0x";
const JS_OCTAL: &str = "0o";
const JS_BINARY: &str = "0b";
const JS_INFINITY: &str = "Infinity";
const JS_NAN: &str = "NaN";
const HEX_RADIX: u32 = 16;
const OCTAL_RADIX: u32 = 8;
const BINARY_RADIX: u32 = 2;
const EXPONENT_MIN: i32 = -6;
const EXPONENT_MAX: i32 = 21;

#[derive(Clone, Debug, PartialEq)]
pub enum Js {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<Js>),
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Text(String),
    Ident(String),
    Op(&'static str),
    Punct(char),
}

#[derive(Debug)]
enum Ast {
    Literal(Js),
    Ident(String),
    Member(Box<Ast>, String),
    Index(Box<Ast>, Box<Ast>),
    Call(Box<Ast>, Vec<Ast>),
    Unary(&'static str, Box<Ast>),
    Binary(&'static str, Box<Ast>, Box<Ast>),
    Ternary(Box<Ast>, Box<Ast>, Box<Ast>),
    Array(Vec<Ast>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Method {
    Split,
    Includes,
    IndexOf,
    StartsWith,
    EndsWith,
}

const METHODS: [(&str, Method); 5] = [
    ("split", Method::Split),
    ("includes", Method::Includes),
    ("indexOf", Method::IndexOf),
    ("startsWith", Method::StartsWith),
    ("endsWith", Method::EndsWith),
];

#[derive(Debug)]
pub struct Condition(Expr);

#[derive(Debug)]
enum Expr {
    Literal(Js),
    Value(String),
    Not(Box<Expr>),
    Unary(&'static str, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Array(Vec<Expr>),
    Length(Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Helper,
    Method(Method, Box<Expr>, Vec<Expr>),
}

struct Thrown;

type Run = Result<Js, Thrown>;

fn tokenize(text: &str) -> Option<Vec<Token>> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut idx = 0;
    while idx < chars.len() {
        let ch = chars[idx];
        let next = chars.get(idx + 1).copied();
        if ch.is_whitespace() {
            idx += 1;
        } else if ch.is_ascii_digit() || (ch == '.' && next.is_some_and(|ch| ch.is_ascii_digit())) {
            let (number, used) = number_token(&chars[idx..])?;
            tokens.push(Token::Number(number));
            idx += used;
        } else if ch == '\'' || ch == '"' {
            let (text, used) = string_token(&chars[idx..])?;
            tokens.push(Token::Text(text));
            idx += used;
        } else if ch.is_ascii_alphabetic() || ch == '_' || ch == '$' {
            let len = chars[idx..]
                .iter()
                .take_while(|ch| ch.is_ascii_alphanumeric() || **ch == '_' || **ch == '$')
                .count();
            tokens.push(Token::Ident(chars[idx..idx + len].iter().collect()));
            idx += len;
        } else if PUNCTUATION.contains(&ch) {
            tokens.push(Token::Punct(ch));
            idx += 1;
        } else {
            let rest: String = chars[idx..chars.len().min(idx + 3)].iter().collect();
            let op = OPERATORS.into_iter().find(|op| rest.starts_with(op))?;
            tokens.push(Token::Op(op));
            idx += op.len();
        }
    }
    Some(tokens)
}

fn number_token(chars: &[char]) -> Option<(f64, usize)> {
    let mut len = chars.iter().take_while(|ch| ch.is_ascii_digit() || **ch == '.').count();
    if matches!(chars.get(len), Some('e' | 'E')) {
        let sign = usize::from(matches!(chars.get(len + 1), Some('+' | '-')));
        let digits = chars[len + 1 + sign..].iter().take_while(|ch| ch.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        len += 1 + sign + digits;
    }
    let text: String = chars[..len].iter().collect();
    Some((text.parse().ok()?, len))
}

fn string_token(chars: &[char]) -> Option<(String, usize)> {
    let quote = chars[0];
    let mut text = String::new();
    let mut idx = 1;
    while let Some(&ch) = chars.get(idx) {
        idx += 1;
        if ch == quote {
            return Some((text, idx));
        }
        if ch != '\\' {
            text.push(ch);
            continue;
        }
        let escaped = *chars.get(idx)?;
        idx += 1;
        match escaped {
            'n' => text.push('\n'),
            'f' => text.push('\u{c}'),
            'r' => text.push('\r'),
            't' => text.push('\t'),
            'v' => text.push('\u{b}'),
            'u' => {
                let hex: String = chars.get(idx..idx + UNICODE_ESCAPE_LEN)?.iter().collect();
                text.push(char::from_u32(u32::from_str_radix(&hex, HEX_RADIX).ok()?)?);
                idx += UNICODE_ESCAPE_LEN;
            }
            other => text.push(other),
        }
    }
    None
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn eat_op(&mut self, wanted: &[&str]) -> Option<&'static str> {
        if let Some(Token::Op(op)) = self.peek()
            && wanted.contains(op)
        {
            let op = *op;
            self.pos += 1;
            return Some(op);
        }
        None
    }

    fn eat_punct(&mut self, wanted: char) -> bool {
        let found = self.peek() == Some(&Token::Punct(wanted));
        self.pos += usize::from(found);
        found
    }

    fn deeper(&mut self) -> Option<()> {
        self.depth += 1;
        (self.depth <= MAX_DEPTH).then_some(())
    }

    fn nested(&mut self, parse: fn(&mut Self) -> Option<Ast>) -> Option<Ast> {
        self.deeper()?;
        let node = parse(self)?;
        self.depth -= 1;
        Some(node)
    }

    fn statement(&mut self) -> Option<Ast> {
        let expr = self.ternary()?;
        self.eat_punct(';');
        self.peek().is_none().then_some(expr)
    }

    fn ternary(&mut self) -> Option<Ast> {
        self.nested(Self::conditional)
    }

    fn conditional(&mut self) -> Option<Ast> {
        let test = self.binary(0)?;
        if !self.eat_punct('?') {
            return Some(test);
        }
        let then = self.ternary()?;
        if !self.eat_punct(':') {
            return None;
        }
        let otherwise = self.ternary()?;
        Some(Ast::Ternary(Box::new(test), Box::new(then), Box::new(otherwise)))
    }

    fn binary(&mut self, level: usize) -> Option<Ast> {
        const LEVELS: [&[&str]; 6] = [
            &[OP_OR],
            &[OP_AND],
            &[OP_EQ, OP_NE, OP_STRICT_EQ, OP_STRICT_NE],
            &[OP_LT, OP_GT, OP_LE, OP_GE],
            &[OP_PLUS, OP_MINUS],
            &[OP_TIMES, OP_DIVIDE, OP_REMAINDER],
        ];
        let Some(ops) = LEVELS.get(level) else { return self.unary() };
        let outer = self.depth;
        let mut left = self.binary(level + 1)?;
        while let Some(op) = self.eat_op(ops) {
            self.deeper()?;
            let right = self.binary(level + 1)?;
            left = Ast::Binary(op, Box::new(left), Box::new(right));
        }
        self.depth = outer;
        Some(left)
    }

    fn unary(&mut self) -> Option<Ast> {
        if let Some(op) = self.eat_op(&[OP_PLUS, OP_MINUS, OP_NOT]) {
            return Some(Ast::Unary(op, Box::new(self.nested(Self::unary)?)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Option<Ast> {
        let outer = self.depth;
        let mut node = self.primary()?;
        loop {
            if matches!(self.peek(), Some(Token::Punct('.' | '[' | '('))) {
                self.deeper()?;
            }
            if self.eat_punct('.') {
                let Some(Token::Ident(name)) = self.peek().cloned() else { return None };
                self.pos += 1;
                node = Ast::Member(Box::new(node), name);
            } else if self.eat_punct('[') {
                let index = self.ternary()?;
                if !self.eat_punct(']') {
                    return None;
                }
                node = Ast::Index(Box::new(node), Box::new(index));
            } else if self.eat_punct('(') {
                node = Ast::Call(Box::new(node), self.list(')')?);
            } else {
                self.depth = outer;
                return Some(node);
            }
        }
    }

    fn list(&mut self, close: char) -> Option<Vec<Ast>> {
        let mut items = Vec::new();
        if self.eat_punct(close) {
            return Some(items);
        }
        loop {
            items.push(self.ternary()?);
            if self.eat_punct(close) {
                return Some(items);
            }
            if !self.eat_punct(',') {
                return None;
            }
            if self.eat_punct(close) {
                return Some(items);
            }
        }
    }

    fn primary(&mut self) -> Option<Ast> {
        let token = self.peek()?.clone();
        self.pos += 1;
        match token {
            Token::Punct('(') => {
                let inner = self.ternary()?;
                self.eat_punct(')').then_some(inner)
            }
            Token::Punct('[') => Some(Ast::Array(self.list(']')?)),
            Token::Number(number) => Some(Ast::Literal(Js::Number(number))),
            Token::Text(text) => Some(Ast::Literal(Js::Text(text))),
            Token::Ident(name) if RESERVED.contains(&name.as_str()) => None,
            Token::Ident(name) => Some(
                LITERALS
                    .into_iter()
                    .find(|(word, _)| *word == name)
                    .map_or(Ast::Ident(name), |(_, value)| Ast::Literal(value)),
            ),
            Token::Punct(_) | Token::Op(_) => None,
        }
    }
}

struct Compiler {
    nodes: usize,
}

impl Compiler {
    fn boxed(&mut self, ast: &Ast, depth: usize) -> Option<Box<Expr>> {
        self.compile(ast, depth + 1).map(Box::new)
    }

    fn all(&mut self, items: &[Ast], depth: usize) -> Option<Vec<Expr>> {
        items.iter().map(|item| self.compile(item, depth + 1)).collect()
    }

    fn compile(&mut self, ast: &Ast, depth: usize) -> Option<Expr> {
        self.nodes += 1;
        if self.nodes > MAX_NODES || depth > MAX_DEPTH {
            return None;
        }
        Some(match ast {
            Ast::Literal(Js::Text(text)) if text.len() > MAX_TEXT_LEN => return None,
            Ast::Literal(value) => Expr::Literal(value.clone()),
            Ast::Unary(OP_NOT, arg) => Expr::Not(self.boxed(arg, depth)?),
            Ast::Unary(op, arg) => Expr::Unary(op, self.boxed(arg, depth)?),
            Ast::Binary(OP_AND, left, right) => {
                Expr::And(self.boxed(left, depth)?, self.boxed(right, depth)?)
            }
            Ast::Binary(OP_OR, left, right) => {
                Expr::Or(self.boxed(left, depth)?, self.boxed(right, depth)?)
            }
            Ast::Binary(op, left, right) => {
                Expr::Binary(op, self.boxed(left, depth)?, self.boxed(right, depth)?)
            }
            Ast::Ternary(test, then, otherwise) => Expr::Ternary(
                self.boxed(test, depth)?,
                self.boxed(then, depth)?,
                self.boxed(otherwise, depth)?,
            ),
            Ast::Array(items) if items.len() <= MAX_ARRAY_LEN => {
                Expr::Array(self.all(items, depth)?)
            }
            Ast::Member(object, member) => match (object.as_ref(), member.as_str()) {
                (Ast::Ident(name), VALUE_MEMBER) => Expr::Value(name.clone()),
                (_, LENGTH_MEMBER) => Expr::Length(self.boxed(object, depth)?),
                _ => return None,
            },
            Ast::Index(object, index) => {
                Expr::Index(self.boxed(object, depth)?, self.boxed(index, depth)?)
            }
            Ast::Call(callee, args) => match callee.as_ref() {
                Ast::Ident(_) if args.is_empty() => Expr::Helper,
                Ast::Member(object, member) if args.len() <= MAX_METHOD_ARGS => {
                    let method = METHODS.iter().find(|(name, _)| name == member)?.1;
                    Expr::Method(method, self.boxed(object, depth)?, self.all(args, depth)?)
                }
                _ => return None,
            },
            Ast::Array(_) | Ast::Ident(_) => return None,
        })
    }
}

impl Condition {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.len() > MAX_CONDITION_LEN {
            return None;
        }
        let mut parser = Parser { tokens: tokenize(text)?, pos: 0, depth: 0 };
        let ast = parser.statement()?;
        Compiler { nodes: 0 }.compile(&ast, 0).map(Self)
    }

    pub fn holds<F>(&self, value_of: F) -> Option<bool>
    where
        F: Fn(&str) -> Option<ScenePropertyValue>,
    {
        let result = run(&self.0, &|name: &str| value_of(name).map_or(Js::Undefined, js_of));
        result.and_then(primitive).ok().map(|value| truthy(&value))
    }
}

#[must_use]
pub fn evaluate<F>(condition: &str, value_of: F) -> Option<bool>
where
    F: Fn(&str) -> Option<ScenePropertyValue>,
{
    Condition::parse(condition)?.holds(value_of)
}

fn js_of(value: ScenePropertyValue) -> Js {
    match value {
        ScenePropertyValue::Absent => Js::Undefined,
        ScenePropertyValue::Flag(flag) => Js::Bool(flag),
        ScenePropertyValue::Number(number) => Js::Number(number),
        ScenePropertyValue::Text(text) => Js::Text(text),
        ScenePropertyValue::Vector(_) | ScenePropertyValue::Shortcut(_) => {
            Js::Text(value.display())
        }
    }
}

fn primitive(value: Js) -> Run {
    match value {
        Js::Array(_) => Err(Thrown),
        Js::Text(text) if text.len() > MAX_TEXT_LEN => Err(Thrown),
        other => Ok(other),
    }
}

fn run(expr: &Expr, lookup: &dyn Fn(&str) -> Js) -> Run {
    let eval = |expr: &Expr| run(expr, lookup);
    let value = |expr: &Expr| run(expr, lookup).and_then(primitive);
    match expr {
        Expr::Literal(literal) => Ok(literal.clone()),
        Expr::Value(name) => primitive(lookup(name)),
        Expr::Not(arg) => Ok(Js::Bool(!truthy(&eval(arg)?))),
        Expr::Unary(op, arg) => {
            let arg = value(arg)?;
            let number = if arg == Js::Undefined { 0.0 } else { to_number(&arg) };
            Ok(Js::Number(if *op == OP_MINUS { -number } else { number }))
        }
        Expr::Binary(op, left, right) => binary(op, &value(left)?, &value(right)?),
        Expr::And(left, right) => {
            let left = eval(left)?;
            if truthy(&left) { eval(right) } else { Ok(left) }
        }
        Expr::Or(left, right) => {
            let left = eval(left)?;
            if truthy(&left) { Ok(left) } else { eval(right) }
        }
        Expr::Ternary(test, then, otherwise) => {
            if truthy(&eval(test)?) {
                eval(then)
            } else {
                eval(otherwise)
            }
        }
        Expr::Array(items) => Ok(Js::Array(items.iter().map(value).collect::<Result<_, _>>()?)),
        Expr::Length(object) => match eval(object)? {
            Js::Undefined | Js::Null => Ok(Js::Undefined),
            Js::Text(text) => Ok(Js::Number(units(&text).len() as f64)),
            Js::Array(items) => Ok(Js::Number(items.len() as f64)),
            _ => Err(Thrown),
        },
        Expr::Index(object, index) => {
            let object = eval(object)?;
            if matches!(object, Js::Undefined | Js::Null) {
                return Ok(Js::Undefined);
            }
            let Js::Number(index) = value(index)? else { return Err(Thrown) };
            if index < 0.0 || !index.is_finite() || index.fract() != 0.0 {
                return Err(Thrown);
            }
            let index = index as usize;
            match object {
                Js::Text(text) => Ok(units(&text)
                    .get(index)
                    .map_or(Js::Undefined, |unit| Js::Text(String::from_utf16_lossy(&[*unit])))),
                Js::Array(items) => Ok(items.get(index).cloned().unwrap_or(Js::Undefined)),
                _ => Err(Thrown),
            }
        }
        Expr::Helper => Err(Thrown),
        Expr::Method(method, object, args) => {
            let object = eval(object)?;
            if matches!(object, Js::Undefined | Js::Null) {
                return Ok(Js::Undefined);
            }
            let args: Vec<Js> = args.iter().map(value).collect::<Result<_, _>>()?;
            call(*method, &object, &args)
        }
    }
}

#[expect(clippy::min_ident_chars, reason = "JavaScript abstract equality operands")]
fn loose_equal(a: &Js, b: &Js) -> bool {
    match (a, b) {
        (Js::Undefined | Js::Null, Js::Undefined | Js::Null) => true,
        (Js::Undefined | Js::Null, _) | (_, Js::Undefined | Js::Null) => false,
        (Js::Bool(_), _) => loose_equal(&Js::Number(to_number(a)), b),
        (_, Js::Bool(_)) => loose_equal(a, &Js::Number(to_number(b))),
        (Js::Number(x), Js::Text(_)) => *x == to_number(b),
        (Js::Text(_), Js::Number(y)) => to_number(a) == *y,
        _ => strict_equal(a, b),
    }
}

#[expect(clippy::min_ident_chars, reason = "JavaScript strict equality operands")]
fn strict_equal(a: &Js, b: &Js) -> bool {
    match (a, b) {
        (Js::Number(x), Js::Number(y)) => x == y,
        (Js::Array(_), Js::Array(_)) => false,
        _ => a == b,
    }
}

fn binary(op: &str, left: &Js, right: &Js) -> Run {
    let number = |value: f64| Ok(Js::Number(value));
    let flag = |value: bool| Ok(Js::Bool(value));
    let (lhs, rhs) = (to_number(left), to_number(right));
    match op {
        OP_PLUS => match (left, right) {
            (Js::Undefined, _) => Ok(right.clone()),
            (_, Js::Undefined) => Ok(left.clone()),
            (Js::Text(_), _) | (_, Js::Text(_)) => {
                primitive(Js::Text(to_text(left) + &to_text(right)))
            }
            _ => number(lhs + rhs),
        },
        OP_MINUS => {
            let defined = |value: &Js, as_number: f64| {
                if *value == Js::Undefined { 0.0 } else { as_number }
            };
            number(defined(left, lhs) - defined(right, rhs))
        }
        OP_TIMES => number(lhs * rhs),
        OP_DIVIDE => number(lhs / rhs),
        OP_REMAINDER => number(lhs % rhs),
        OP_EQ => flag(loose_equal(left, right)),
        OP_NE => flag(!loose_equal(left, right)),
        OP_STRICT_EQ => flag(strict_equal(left, right)),
        OP_STRICT_NE => flag(!strict_equal(left, right)),
        _ => flag(relation(op, left, right)),
    }
}

fn relation(op: &str, left: &Js, right: &Js) -> bool {
    let order = if let (Js::Text(lhs), Js::Text(rhs)) = (left, right) {
        Some(units(lhs).cmp(&units(rhs)))
    } else {
        to_number(left).partial_cmp(&to_number(right))
    };
    let Some(order) = order else { return false };
    match op {
        OP_LT => order.is_lt(),
        OP_GT => order.is_gt(),
        OP_LE => order.is_le(),
        _ => order.is_ge(),
    }
}

fn call(method: Method, object: &Js, args: &[Js]) -> Run {
    let arg = |idx: usize| args.get(idx).cloned().unwrap_or(Js::Undefined);
    match (method, object) {
        (Method::Split, Js::Text(text)) => split(text, &arg(0), &arg(1)),
        (Method::Includes | Method::IndexOf, Js::Text(text)) => {
            let found = find(text, &to_text(&arg(0)), integer(&arg(1)));
            Ok(if method == Method::Includes {
                Js::Bool(found.is_some())
            } else {
                Js::Number(found.map_or(-1.0, |idx| idx as f64))
            })
        }
        (Method::Includes | Method::IndexOf, Js::Array(items)) => {
            let wanted = arg(0);
            let start = integer(&arg(1));
            let start = if start < 0.0 { (items.len() as f64 + start).max(0.0) } else { start };
            let found = items.iter().enumerate().skip(start as usize).find(|(_, item)| {
                strict_equal(item, &wanted)
                    || (method == Method::Includes && is_nan(item) && is_nan(&wanted))
            });
            Ok(if method == Method::Includes {
                Js::Bool(found.is_some())
            } else {
                Js::Number(found.map_or(-1.0, |(idx, _)| idx as f64))
            })
        }
        (Method::StartsWith | Method::EndsWith, Js::Text(text)) => {
            let text = units(text);
            let wanted = units(&to_text(&arg(0)));
            let ends = method == Method::EndsWith;
            let position =
                if ends && arg(1) == Js::Undefined { text.len() as f64 } else { integer(&arg(1)) };
            let position = position.clamp(0.0, text.len() as f64) as usize;
            let start = if ends { position.checked_sub(wanted.len()) } else { Some(position) };
            Ok(Js::Bool(start.is_some_and(|start| {
                text.get(start..start + wanted.len()) == Some(wanted.as_slice())
            })))
        }
        _ => Err(Thrown),
    }
}

fn split(text: &str, separator: &Js, limit: &Js) -> Run {
    let limit = if *limit == Js::Undefined { u32::MAX as usize } else { to_uint32(limit) };
    if limit == 0 {
        return Ok(Js::Array(Vec::new()));
    }
    if *separator == Js::Undefined {
        return Ok(Js::Array(vec![Js::Text(text.to_string())]));
    }
    let separator = to_text(separator);
    let parts: Vec<Js> = if separator.is_empty() {
        let units = units(text);
        if units.len().min(limit) > MAX_ARRAY_LEN {
            return Err(Thrown);
        }
        units.iter().take(limit).map(|unit| Js::Text(String::from_utf16_lossy(&[*unit]))).collect()
    } else {
        text.split(separator.as_str()).take(limit).map(|part| Js::Text(part.to_string())).collect()
    };
    if parts.len() > MAX_ARRAY_LEN {
        return Err(Thrown);
    }
    Ok(Js::Array(parts))
}

fn find(text: &str, wanted: &str, from: f64) -> Option<usize> {
    let text = units(text);
    let wanted = units(wanted);
    let from = from.clamp(0.0, text.len() as f64) as usize;
    if wanted.is_empty() {
        return Some(from);
    }
    (from..=text.len().saturating_sub(wanted.len()))
        .find(|start| text.get(*start..start + wanted.len()) == Some(wanted.as_slice()))
}

fn to_uint32(value: &Js) -> usize {
    let number = to_number(value);
    if number.is_finite() { number.trunc().rem_euclid(UINT32_RANGE) as usize } else { 0 }
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn is_nan(value: &Js) -> bool {
    matches!(value, Js::Number(number) if number.is_nan())
}

fn integer(value: &Js) -> f64 {
    let number = to_number(value);
    if number.is_nan() { 0.0 } else { number.trunc() }
}

fn truthy(value: &Js) -> bool {
    match value {
        Js::Undefined | Js::Null => false,
        Js::Bool(flag) => *flag,
        Js::Number(number) => *number != 0.0 && !number.is_nan(),
        Js::Text(text) => !text.is_empty(),
        Js::Array(_) => true,
    }
}

fn to_number(value: &Js) -> f64 {
    match value {
        Js::Undefined | Js::Array(_) => f64::NAN,
        Js::Null => 0.0,
        Js::Bool(flag) => f64::from(u8::from(*flag)),
        Js::Number(number) => *number,
        Js::Text(text) => text_number(text),
    }
}

fn text_number(text: &str) -> f64 {
    let text = text.trim();
    if text.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [(JS_HEX, HEX_RADIX), (JS_OCTAL, OCTAL_RADIX), (JS_BINARY, BINARY_RADIX)]
    {
        if let Some(digits) =
            text.get(..prefix.len()).filter(|head| head.eq_ignore_ascii_case(prefix))
        {
            return u64::from_str_radix(&text[digits.len()..], radix)
                .map_or(f64::NAN, |parsed| parsed as f64);
        }
    }
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if unsigned == JS_INFINITY {
        return if text.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    let decimal =
        unsigned.chars().all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | 'e' | 'E' | '+' | '-'))
            && unsigned.starts_with(|ch: char| ch.is_ascii_digit() || ch == '.');
    if decimal { text.parse().unwrap_or(f64::NAN) } else { f64::NAN }
}

pub fn to_text(value: &Js) -> String {
    match value {
        Js::Undefined => JS_UNDEFINED.to_string(),
        Js::Null => JS_NULL.to_string(),
        Js::Bool(flag) => flag.to_string(),
        Js::Number(number) => number_text(*number),
        Js::Text(text) => text.clone(),
        Js::Array(items) => items.iter().map(to_text).collect::<Vec<_>>().join(ARRAY_SEPARATOR),
    }
}

fn number_text(number: f64) -> String {
    if number.is_nan() {
        return JS_NAN.into();
    }
    if number.is_infinite() {
        return if number < 0.0 { format!("-{JS_INFINITY}") } else { JS_INFINITY.into() };
    }
    if number == 0.0 {
        return JS_ZERO.into();
    }
    let exponent = number.abs().log10().floor() as i32;
    if (EXPONENT_MIN..EXPONENT_MAX).contains(&exponent) {
        return format!("{number}");
    }
    let scientific = format!("{number:e}");
    match scientific.split_once('e') {
        Some((mantissa, power)) if !power.starts_with('-') => format!("{mantissa}e+{power}"),
        _ => scientific,
    }
}

#[cfg(test)]
#[path = "condition_tests.rs"]
mod tests;
