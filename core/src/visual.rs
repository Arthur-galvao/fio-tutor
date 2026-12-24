//! Interactive visuals the teacher can attach to a lesson screen.
//!
//! The AI writes them as JSON, so nothing here trusts the input: sizes are
//! bounded and formulas run on a tiny evaluator that can only do arithmetic.

use serde_json::{Map as Object, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Visual {
    /// Also what a screen reader says.
    pub caption: String,
    pub controls: Vec<Control>,
    pub readouts: Vec<Readout>,
    pub art: Art,
}

/// A slider; formulas see its value under `name`.
#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub name: String,
    pub label: String,
    pub unit: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub start: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Readout {
    pub label: String,
    pub value: Expr,
    pub unit: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Art {
    Plot(Plot),
    Bars(Bars),
    Steps(Vec<Stage>),
    Map(Map),
    Table(Table),
    /// Marks on a canvas 100 wide by 60 high, y growing downwards.
    Scene(Vec<Mark>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plot {
    pub x_label: String,
    pub y_label: String,
    pub x_min: f64,
    pub x_max: f64,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub label: String,
    /// Sees `x` at index `controls.len()`.
    pub y: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bars {
    pub unit: String,
    pub bars: Vec<Bar>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub label: String,
    pub value: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub label: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub label: String,
    pub text: String,
}

/// `from` and `to` index into [`Map::nodes`].
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub tone: Tone,
    pub shape: Shape,
}

/// A role in the theme, so the AI never picks colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Ink,
    Soft,
    Accent,
    Cool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Line {
        x1: Expr,
        y1: Expr,
        x2: Expr,
        y2: Expr,
        arrow: bool,
        dashed: bool,
    },
    Circle {
        x: Expr,
        y: Expr,
        r: Expr,
        filled: bool,
    },
    Rect {
        x: Expr,
        y: Expr,
        w: Expr,
        h: Expr,
        filled: bool,
    },
    Path {
        points: Vec<(Expr, Expr)>,
        closed: bool,
        filled: bool,
    },
    Text {
        x: Expr,
        y: Expr,
        text: String,
    },
}

/// A formula compiled to postfix, so evaluating it never recurses.
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    ops: Vec<Op>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Num(f64),
    Var(usize),
    Neg,
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Min,
    Max,
    /// Index into [`FUNCTIONS`]; function pointers do not compare reliably.
    Call(usize),
}

impl Expr {
    /// The value for these variables, or `None` if any step of the formula is
    /// not a finite number or a variable is missing.
    pub fn at(&self, values: &[f64]) -> Option<f64> {
        let mut stack: Vec<f64> = Vec::with_capacity(self.ops.len());
        for op in &self.ops {
            let result = match *op {
                Op::Num(number) => number,
                Op::Var(index) => *values.get(index)?,
                Op::Neg => -stack.pop()?,
                Op::Call(index) => (FUNCTIONS.get(index)?.1)(stack.pop()?),
                binary => {
                    let right = stack.pop()?;
                    let left = stack.pop()?;
                    match binary {
                        Op::Add => left + right,
                        Op::Sub => left - right,
                        Op::Mul => left * right,
                        Op::Div => left / right,
                        Op::Pow => left.powf(right),
                        Op::Min => left.min(right),
                        Op::Max => left.max(right),
                        _ => return None,
                    }
                }
            };
            // Checked at every step: `1/(1/0)` must not come back as zero.
            if !result.is_finite() {
                return None;
            }
            stack.push(result);
        }
        stack.pop()
    }
}

impl Visual {
    /// One value per control, in order.
    pub fn start_values(&self) -> Vec<f64> {
        self.controls.iter().map(|control| control.start).collect()
    }
}

const FORMULA_BYTES: usize = 200;
const FORMULA_NODES: usize = 64;
const FORMULA_DEPTH: usize = 16;
const LARGEST: f64 = 1e12;
const LABEL: usize = 40;
const UNIT: usize = 8;
const TEXT: usize = 200;

type Function = (&'static str, fn(f64) -> f64);

/// The one-argument functions; `min` and `max` are operators of their own.
const FUNCTIONS: [Function; 14] = [
    ("sin", f64::sin),
    ("cos", f64::cos),
    ("tan", f64::tan),
    ("asin", f64::asin),
    ("acos", f64::acos),
    ("atan", f64::atan),
    ("sqrt", f64::sqrt),
    ("abs", f64::abs),
    ("exp", f64::exp),
    ("ln", f64::ln),
    ("log10", f64::log10),
    ("floor", f64::floor),
    ("ceil", f64::ceil),
    ("round", f64::round),
];

/// The operator behind a function name, and how many arguments it takes.
fn function(name: &str) -> Option<(Op, usize)> {
    match name {
        "min" => Some((Op::Min, 2)),
        "max" => Some((Op::Max, 2)),
        _ => FUNCTIONS
            .iter()
            .position(|(known, _)| *known == name)
            .map(|index| (Op::Call(index), 1)),
    }
}

fn constant(name: &str) -> Option<f64> {
    match name {
        "pi" => Some(std::f64::consts::PI),
        "e" => Some(std::f64::consts::E),
        _ => None,
    }
}

/// Recursive descent. Every recursion goes through [`Parser::nested`], which is
/// what keeps hostile input from overflowing the stack.
struct Parser<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
    variables: &'a [&'a str],
    ops: Vec<Op>,
}

impl<'a> Parser<'a> {
    fn compile(text: &'a str, variables: &'a [&'a str]) -> Result<Expr, String> {
        let text = text.trim();
        if text.len() > FORMULA_BYTES {
            return Err(format!("formula is longer than {FORMULA_BYTES} bytes"));
        }
        let mut parser = Parser {
            text,
            at: 0,
            depth: 0,
            variables,
            ops: Vec::new(),
        };
        parser.sum()?;
        match parser.peek() {
            None => Ok(Expr { ops: parser.ops }),
            Some(_) => Err(parser.unexpected()),
        }
    }

    fn peek(&mut self) -> Option<u8> {
        let bytes = self.text.as_bytes();
        while bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        bytes.get(self.at).copied()
    }

    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.at += 1;
        }
        found
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        if self.eat(byte) {
            Ok(())
        } else {
            Err(format!("expected \"{}\" in the formula", byte as char))
        }
    }

    fn unexpected(&self) -> String {
        match self
            .text
            .get(self.at..)
            .and_then(|rest| rest.chars().next())
        {
            Some(found) => format!("unexpected \"{found}\" in the formula"),
            None => "formula ends too early".into(),
        }
    }

    fn push(&mut self, op: Op) -> Result<(), String> {
        if self.ops.len() == FORMULA_NODES {
            return Err(format!("formula has more than {FORMULA_NODES} terms"));
        }
        self.ops.push(op);
        Ok(())
    }

    fn nested(&mut self, parse: fn(&mut Self) -> Result<(), String>) -> Result<(), String> {
        if self.depth == FORMULA_DEPTH {
            return Err(format!(
                "formula is nested more than {FORMULA_DEPTH} levels deep"
            ));
        }
        self.depth += 1;
        parse(self)?;
        self.depth -= 1;
        Ok(())
    }

    fn sum(&mut self) -> Result<(), String> {
        self.product()?;
        loop {
            let op = match self.peek() {
                Some(b'+') => Op::Add,
                Some(b'-') => Op::Sub,
                _ => return Ok(()),
            };
            self.at += 1;
            self.product()?;
            self.push(op)?;
        }
    }

    fn product(&mut self) -> Result<(), String> {
        self.signed()?;
        loop {
            let op = match self.peek() {
                Some(b'*') => Op::Mul,
                Some(b'/') => Op::Div,
                _ => return Ok(()),
            };
            self.at += 1;
            self.signed()?;
            self.push(op)?;
        }
    }

    /// Unary minus binds looser than `^`, so `-2^2` is `-4`.
    fn signed(&mut self) -> Result<(), String> {
        if self.eat(b'-') {
            self.nested(Self::signed)?;
            return self.push(Op::Neg);
        }
        self.atom()?;
        if self.eat(b'^') {
            // The exponent is parsed the same way, which makes `^` right associative.
            self.nested(Self::signed)?;
            self.push(Op::Pow)?;
        }
        Ok(())
    }

    fn atom(&mut self) -> Result<(), String> {
        match self.peek() {
            Some(b'(') => {
                self.at += 1;
                self.nested(Self::sum)?;
                self.expect(b')')
            }
            Some(byte) if byte.is_ascii_digit() || byte == b'.' => self.number(),
            Some(byte) if byte.is_ascii_alphabetic() || byte == b'_' => self.name(),
            _ => Err(self.unexpected()),
        }
    }

    fn digits(&mut self) {
        let bytes = self.text.as_bytes();
        while bytes
            .get(self.at)
            .is_some_and(|b| b.is_ascii_digit() || *b == b'.')
        {
            self.at += 1;
        }
    }

    fn number(&mut self) -> Result<(), String> {
        let start = self.at;
        self.digits();
        let bytes = self.text.as_bytes();
        if matches!(bytes.get(self.at), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(bytes.get(self.at + 1), Some(b'+' | b'-')));
            if bytes
                .get(self.at + 1 + sign)
                .is_some_and(u8::is_ascii_digit)
            {
                self.at += 1 + sign;
                self.digits();
            }
        }
        let written = &self.text[start..self.at];
        match written.parse::<f64>() {
            Ok(number) if number.abs() <= LARGEST => self.push(Op::Num(number)),
            _ => Err(format!("\"{written}\" is not a usable number")),
        }
    }

    fn name(&mut self) -> Result<(), String> {
        let start = self.at;
        let bytes = self.text.as_bytes();
        while bytes
            .get(self.at)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            self.at += 1;
        }
        let name = &self.text[start..self.at];
        if let Some((op, arguments)) = function(name) {
            self.expect(b'(')?;
            self.nested(Self::sum)?;
            for _ in 1..arguments {
                self.expect(b',')?;
                self.nested(Self::sum)?;
            }
            self.expect(b')')?;
            return self.push(op);
        }
        if let Some(number) = constant(name) {
            return self.push(Op::Num(number));
        }
        match self.variables.iter().position(|known| *known == name) {
            Some(index) => self.push(Op::Var(index)),
            None if name == "x" => Err("\"x\" only exists in plot lines".into()),
            None => Err(format!("unknown name \"{name}\"")),
        }
    }
}

/// One JSON object of the visual, remembering where it sits for error messages.
struct Fields<'a> {
    object: &'a Object<String, Value>,
    path: String,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Value, path: String) -> Result<Self, String> {
        match value.as_object() {
            Some(object) => Ok(Fields { object, path }),
            None if path.is_empty() => Err("the visual must be a JSON object".into()),
            None => Err(format!("{path} must be an object")),
        }
    }

    fn name(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.into()
        } else {
            format!("{}.{key}", self.path)
        }
    }

    /// An explicit `null` counts as absent.
    fn get(&self, key: &str) -> Option<&'a Value> {
        self.object.get(key).filter(|value| !value.is_null())
    }

    fn required(&self, key: &str) -> Result<&'a Value, String> {
        self.get(key)
            .ok_or_else(|| format!("{} is missing", self.name(key)))
    }

    /// A string that may be absent or blank.
    fn optional(&self, key: &str, limit: usize) -> Result<String, String> {
        match self.get(key) {
            Some(value) => string(value, &self.name(key), limit),
            None => Ok(String::new()),
        }
    }

    /// A string that has to say something.
    fn text(&self, key: &str, limit: usize) -> Result<String, String> {
        let name = self.name(key);
        filled(string(self.required(key)?, &name, limit)?, &name)
    }

    fn number(&self, key: &str) -> Result<f64, String> {
        self.required(key)?
            .as_f64()
            .filter(|number| number.abs() <= LARGEST)
            .ok_or_else(|| {
                format!(
                    "{} must be a number no larger than 1e12 in size",
                    self.name(key)
                )
            })
    }

    fn flag(&self, key: &str) -> Result<bool, String> {
        match self.get(key) {
            Some(value) => value
                .as_bool()
                .ok_or_else(|| format!("{} must be true or false", self.name(key))),
            None => Ok(false),
        }
    }

    fn formula(&self, key: &str, variables: &[&str]) -> Result<Expr, String> {
        formula(self.required(key)?, &self.name(key), variables)
    }

    /// The length is checked before anything reads the items.
    fn list(&self, key: &str, least: usize, most: usize) -> Result<&'a [Value], String> {
        sized(self.required(key)?, &self.name(key), least, most)
    }

    /// Each item of a list of objects, turned into `T`.
    fn each<T>(
        &self,
        key: &str,
        least: usize,
        most: usize,
        mut read: impl FnMut(Fields<'a>) -> Result<T, String>,
    ) -> Result<Vec<T>, String> {
        self.list(key, least, most)?
            .iter()
            .enumerate()
            .map(|(i, item)| read(Fields::new(item, format!("{}[{i}]", self.name(key)))?))
            .collect()
    }
}

fn sized<'a>(
    value: &'a Value,
    name: &str,
    least: usize,
    most: usize,
) -> Result<&'a [Value], String> {
    match value.as_array() {
        Some(items) if (least..=most).contains(&items.len()) => Ok(items),
        Some(_) if least == most => Err(format!("{name} must have exactly {least} items")),
        Some(_) => Err(format!("{name} must have {least} to {most} items")),
        None => Err(format!("{name} must be a list")),
    }
}

fn string(value: &Value, name: &str, limit: usize) -> Result<String, String> {
    let text = value
        .as_str()
        .ok_or_else(|| format!("{name} must be a string"))?
        .trim();
    if text.chars().count() > limit {
        return Err(format!("{name} is longer than {limit} characters"));
    }
    Ok(text.into())
}

fn filled(text: String, name: &str) -> Result<String, String> {
    if text.is_empty() {
        Err(format!("{name} must not be blank"))
    } else {
        Ok(text)
    }
}

fn formula(value: &Value, name: &str, variables: &[&str]) -> Result<Expr, String> {
    match value {
        Value::String(text) => {
            Parser::compile(text, variables).map_err(|why| format!("{name}: {why}"))
        }
        Value::Number(number) => number
            .as_f64()
            .filter(|number| number.abs() <= LARGEST)
            .map(|number| Expr {
                ops: vec![Op::Num(number)],
            })
            .ok_or_else(|| format!("{name} is larger than 1e12 in size")),
        _ => Err(format!("{name} must be a number or a formula string")),
    }
}

/// Check a visual written by the AI. The error is a sentence it can act on.
pub fn parse(value: &Value) -> Result<Visual, String> {
    let root = Fields::new(value, String::new())?;
    let kind = root.text("type", LABEL)?;
    if !matches!(
        kind.as_str(),
        "plot" | "bars" | "steps" | "map" | "table" | "scene"
    ) {
        return Err("type must be plot, bars, steps, map, table or scene".into());
    }
    let caption = root.text("caption", 160)?;

    if !matches!(kind.as_str(), "plot" | "bars" | "scene") {
        for key in ["controls", "readouts"] {
            let empty = root
                .get(key)
                .is_none_or(|v| v.as_array().is_some_and(Vec::is_empty));
            if !empty {
                return Err(format!("{key} are not allowed on a {kind} visual"));
            }
        }
    }

    let controls = match root.get("controls") {
        Some(_) => root.each("controls", 0, 2, control)?,
        None => Vec::new(),
    };
    let names: Vec<&str> = controls.iter().map(|c| c.name.as_str()).collect();
    if names.len() == 2 && names[0] == names[1] {
        return Err("controls[1].name repeats another control".into());
    }
    let start: Vec<f64> = controls.iter().map(|c| c.start).collect();
    // A formula that has to give a number before the learner touches anything.
    let shown = |fields: &Fields, key: &str| -> Result<Expr, String> {
        let expr = fields.formula(key, &names)?;
        match expr.at(&start) {
            Some(_) => Ok(expr),
            None => Err(format!(
                "{} has no value at the starting controls",
                fields.name(key)
            )),
        }
    };

    let readouts = match root.get("readouts") {
        Some(_) => root.each("readouts", 0, 3, |readout| {
            Ok(Readout {
                label: readout.text("label", LABEL)?,
                value: shown(&readout, "value")?,
                unit: readout.optional("unit", UNIT)?,
            })
        })?,
        None => Vec::new(),
    };

    let art = match kind.as_str() {
        "plot" => Art::Plot(plot(&root, &names, &start)?),
        "bars" => Art::Bars(Bars {
            unit: root.optional("unit", UNIT)?,
            bars: root.each("bars", 2, 8, |bar| {
                Ok(Bar {
                    label: bar.text("label", LABEL)?,
                    value: shown(&bar, "value")?,
                })
            })?,
        }),
        "steps" => Art::Steps(root.each("steps", 2, 7, |stage| {
            Ok(Stage {
                label: stage.text("label", LABEL)?,
                text: stage.text("text", TEXT)?,
            })
        })?),
        "map" => Art::Map(map(&root)?),
        "table" => Art::Table(table(&root)?),
        _ => Art::Scene(root.each("marks", 1, 40, |mark| {
            Ok(Mark {
                tone: tone(&mark)?,
                shape: shape(&mark, &names, &start, &shown)?,
            })
        })?),
    };

    Ok(Visual {
        caption,
        controls,
        readouts,
        art,
    })
}

fn control(fields: Fields) -> Result<Control, String> {
    let name = fields.text("name", 12)?;
    let starts_with_letter = name.starts_with(|c: char| c.is_ascii_alphabetic());
    let plain = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let taken = name == "x" || function(&name).is_some() || constant(&name).is_some();
    if !starts_with_letter || !plain || taken {
        return Err(format!(
            "{} must be letters, digits or _, start with a letter and not be x, a function or a constant",
            fields.name("name")
        ));
    }
    let label = fields.text("label", LABEL)?;
    let unit = fields.optional("unit", UNIT)?;
    let min = fields.number("min")?;
    let max = fields.number("max")?;
    let step = fields.number("step")?;
    let start = fields.number("start")?;
    if min >= max {
        return Err(format!("{} must be greater than min", fields.name("max")));
    }
    if !(min..=max).contains(&start) {
        return Err(format!(
            "{} must be between min and max",
            fields.name("start")
        ));
    }
    // The margin absorbs rounding in ranges such as 0.1 to 0.7.
    if step <= 0.0 || step > (max - min) * (1.0 + 1e-9) || (max - min) / step > 1000.0 + 1e-6 {
        return Err(format!(
            "{} must be positive, at most max - min, and give at most 1000 steps",
            fields.name("step")
        ));
    }
    Ok(Control {
        name,
        label,
        unit,
        min,
        max,
        step,
        start,
    })
}

fn plot(root: &Fields, names: &[&str], start: &[f64]) -> Result<Plot, String> {
    let x_min = root.number("x_min")?;
    let x_max = root.number("x_max")?;
    if x_min >= x_max {
        return Err("x_max must be greater than x_min".into());
    }
    let mut variables = names.to_vec();
    variables.push("x");
    let mut values = start.to_vec();
    values.push(x_min);
    let lines = root.each("lines", 1, 3, |line| {
        let label = line.text("label", LABEL)?;
        let y = line.formula("y", &variables)?;
        let drawable = (0..64)
            .filter(|&i| {
                values[start.len()] = x_min + (x_max - x_min) * f64::from(i) / 63.0;
                y.at(&values).is_some()
            })
            .take(2)
            .count();
        if drawable < 2 {
            return Err(format!(
                "{} has almost no values between x_min and x_max",
                line.name("y")
            ));
        }
        Ok(Line { label, y })
    })?;
    Ok(Plot {
        x_label: root.optional("x_label", LABEL)?,
        y_label: root.optional("y_label", LABEL)?,
        x_min,
        x_max,
        lines,
    })
}

fn map(root: &Fields) -> Result<Map, String> {
    let mut ids: Vec<String> = Vec::new();
    let nodes = root.each("nodes", 2, 7, |node| {
        let id = node.text("id", LABEL)?;
        if ids.contains(&id) {
            return Err(format!("{} repeats another node", node.name("id")));
        }
        ids.push(id);
        Ok(Node {
            label: node.text("label", LABEL)?,
            text: node.optional("text", TEXT)?,
        })
    })?;
    let links = root.each("links", 1, 10, |link| {
        let end = |key: &str| {
            let id = link.text(key, LABEL)?;
            ids.iter()
                .position(|known| *known == id)
                .ok_or_else(|| format!("{} is not the id of a node", link.name(key)))
        };
        let (from, to) = (end("from")?, end("to")?);
        if from == to {
            return Err(format!("{} must differ from from", link.name("to")));
        }
        Ok(Link {
            from,
            to,
            label: link.optional("label", LABEL)?,
        })
    })?;
    Ok(Map { nodes, links })
}

fn table(root: &Fields) -> Result<Table, String> {
    let columns = root
        .list("columns", 2, 4)?
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let name = format!("columns[{i}]");
            let header = string(value, &name, LABEL)?;
            // The corner above the row names is usually empty.
            if i == 0 {
                Ok(header)
            } else {
                filled(header, &name)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let rows = root
        .list("rows", 1, 6)?
        .iter()
        .enumerate()
        .map(|(r, row)| {
            let width = columns.len();
            sized(row, &format!("rows[{r}]"), width, width)?
                .iter()
                .enumerate()
                .map(|(c, cell)| match cell {
                    Value::Number(number) => Ok(number.to_string()),
                    _ => string(cell, &format!("rows[{r}][{c}]"), 60),
                })
                .collect()
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Table { columns, rows })
}

fn tone(mark: &Fields) -> Result<Tone, String> {
    match mark.optional("tone", LABEL)?.as_str() {
        "" | "ink" => Ok(Tone::Ink),
        "soft" => Ok(Tone::Soft),
        "accent" => Ok(Tone::Accent),
        "cool" => Ok(Tone::Cool),
        _ => Err(format!(
            "{} must be ink, soft, accent or cool",
            mark.name("tone")
        )),
    }
}

fn shape(
    mark: &Fields,
    names: &[&str],
    start: &[f64],
    shown: &impl Fn(&Fields, &str) -> Result<Expr, String>,
) -> Result<Shape, String> {
    let at = |key: &str| shown(mark, key);
    // A radius or side, which also may not be negative.
    let size = |key: &str| {
        let expr = at(key)?;
        if expr.at(start).is_some_and(|n| n < 0.0) {
            return Err(format!("{} must not be negative", mark.name(key)));
        }
        Ok(expr)
    };
    Ok(match mark.text("shape", LABEL)?.as_str() {
        "line" => Shape::Line {
            x1: at("x1")?,
            y1: at("y1")?,
            x2: at("x2")?,
            y2: at("y2")?,
            arrow: mark.flag("arrow")?,
            dashed: mark.flag("dashed")?,
        },
        "circle" => Shape::Circle {
            x: at("x")?,
            y: at("y")?,
            r: size("r")?,
            filled: mark.flag("filled")?,
        },
        "rect" => Shape::Rect {
            x: at("x")?,
            y: at("y")?,
            w: size("w")?,
            h: size("h")?,
            filled: mark.flag("filled")?,
        },
        "path" => {
            let points = mark
                .list("points", 2, 60)?
                .iter()
                .enumerate()
                .map(|(i, point)| {
                    let name = format!("{}[{i}]", mark.name("points"));
                    let pair = sized(point, &name, 2, 2)?;
                    let coordinate = |k: usize| {
                        let name = format!("{name}[{k}]");
                        let expr = formula(&pair[k], &name, names)?;
                        match expr.at(start) {
                            Some(_) => Ok(expr),
                            None => Err(format!("{name} has no value at the starting controls")),
                        }
                    };
                    Ok((coordinate(0)?, coordinate(1)?))
                })
                .collect::<Result<Vec<_>, String>>()?;
            Shape::Path {
                points,
                closed: mark.flag("closed")?,
                filled: mark.flag("filled")?,
            }
        }
        "text" => Shape::Text {
            x: at("x")?,
            y: at("y")?,
            text: mark.text("text", 24)?,
        },
        _ => {
            return Err(format!(
                "{} must be line, circle, rect, path or text",
                mark.name("shape")
            ));
        }
    })
}
