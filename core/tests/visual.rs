use serde_json::{Value, json};
use tutor_core::visual::{Art, Shape, Tone, Visual, parse};

fn accept(value: Value) -> Visual {
    parse(&value).unwrap_or_else(|why| panic!("rejected: {why}\n{value}"))
}

fn reject(value: Value, expected: &str) {
    match parse(&value) {
        Ok(_) => panic!("accepted, expected \"{expected}\": {value}"),
        Err(why) => assert!(why.contains(expected), "\"{why}\" lacks \"{expected}\""),
    }
}

/// `base` with one field replaced; `path` is a JSON pointer.
fn with(mut base: Value, path: &str, value: Value) -> Value {
    let (parent, key) = path.rsplit_once('/').unwrap();
    let parent = base.pointer_mut(parent).unwrap();
    match parent {
        Value::Array(items) => items[key.parse::<usize>().unwrap()] = value,
        other => other[key] = value,
    }
    base
}

fn plot() -> Value {
    json!({"type":"plot","caption":" Juros ",
        "controls":[{"name":"r","label":"Taxa ao mês","unit":"%","min":1,"max":20,"step":1,"start":10}],
        "readouts":[{"label":"Depois de 12 meses","value":"100*(1+r/100)^12","unit":"R$"}],
        "x_label":"Meses","y_label":"R$","x_min":0,"x_max":24,
        "lines":[{"label":"Juros compostos","y":"100*(1+r/100)^x"}]})
}

fn bars() -> Value {
    json!({"type":"bars","caption":"c","unit":"kg",
        "controls":[{"name":"k","label":"K","min":0,"max":5,"step":1,"start":2}],
        "bars":[{"label":"A","value":3},{"label":"B","value":"2*k"}]})
}

fn steps() -> Value {
    json!({"type":"steps","caption":"c",
        "steps":[{"label":"Semente","text":"a"},{"label":"Broto","text":"b"}]})
}

fn map() -> Value {
    json!({"type":"map","caption":"c",
        "nodes":[{"id":"sol","label":"Sol"},{"id":"planta","label":"Planta","text":"verde"}],
        "links":[{"from":"sol","to":"planta","label":"luz"}]})
}

fn table() -> Value {
    json!({"type":"table","caption":"c","columns":["","Mitose","Meiose"],
        "rows":[["Células","2","4"]]})
}

fn scene() -> Value {
    json!({"type":"scene","caption":"c",
        "controls":[{"name":"c","label":"C","min":1,"max":20,"step":1,"start":5}],
        "marks":[
            {"shape":"line","x1":10,"y1":50,"x2":"10+c","y2":50,"arrow":true,"dashed":false,"tone":"accent"},
            {"shape":"circle","x":50,"y":30,"r":"c","filled":true,"tone":"soft"},
            {"shape":"rect","x":1,"y":1,"w":10,"h":5,"tone":"cool"},
            {"shape":"path","points":[[1,2],["c",4]],"closed":true},
            {"shape":"text","x":50,"y":10,"text":"A"}]})
}

#[test]
fn accepts_a_plot() {
    let visual = accept(plot());
    assert_eq!(visual.caption, "Juros");
    assert_eq!(visual.start_values(), [10.0]);
    assert_eq!(visual.controls[0].unit, "%");
    let at_start = visual.readouts[0].value.at(&[10.0]).unwrap();
    assert!((at_start - 313.842_837_672_1).abs() < 1e-6);
    let Art::Plot(plot) = visual.art else {
        panic!("not a plot")
    };
    assert_eq!((plot.x_min, plot.x_max), (0.0, 24.0));
    assert_eq!(plot.x_label, "Meses");
    let y = plot.lines[0].y.at(&[10.0, 2.0]).unwrap();
    assert!((y - 121.0).abs() < 1e-9);
}

#[test]
fn accepts_bars() {
    let visual = accept(bars());
    let start = visual.start_values();
    let Art::Bars(bars) = visual.art else {
        panic!("not bars")
    };
    assert_eq!(bars.unit, "kg");
    assert_eq!(bars.bars[1].label, "B");
    assert_eq!(bars.bars[1].value.at(&start), Some(4.0));
}

#[test]
fn accepts_steps() {
    let Art::Steps(stages) = accept(steps()).art else {
        panic!("not steps")
    };
    assert_eq!(stages.len(), 2);
    assert_eq!(
        (stages[1].label.as_str(), stages[1].text.as_str()),
        ("Broto", "b")
    );
}

#[test]
fn accepts_a_map() {
    let Art::Map(map) = accept(map()).art else {
        panic!("not a map")
    };
    assert_eq!(map.nodes[0].text, "");
    assert_eq!(map.nodes[1].text, "verde");
    assert_eq!((map.links[0].from, map.links[0].to), (0, 1));
    assert_eq!(map.links[0].label, "luz");
}

#[test]
fn accepts_a_table() {
    let Art::Table(table) = accept(table()).art else {
        panic!("not a table")
    };
    assert_eq!(table.columns, ["", "Mitose", "Meiose"]);
    assert_eq!(table.rows, [["Células", "2", "4"]]);
}

#[test]
fn accepts_a_scene() {
    let visual = accept(scene());
    let Art::Scene(marks) = visual.art else {
        panic!("not a scene")
    };
    let tones: Vec<Tone> = marks.iter().map(|m| m.tone).collect();
    assert_eq!(
        tones,
        [Tone::Accent, Tone::Soft, Tone::Cool, Tone::Ink, Tone::Ink]
    );
    let Shape::Line {
        x2, arrow, dashed, ..
    } = &marks[0].shape
    else {
        panic!("not a line")
    };
    assert_eq!((x2.at(&[5.0]), *arrow, *dashed), (Some(15.0), true, false));
    assert!(matches!(
        &marks[1].shape,
        Shape::Circle { filled: true, .. }
    ));
    assert!(matches!(&marks[2].shape, Shape::Rect { filled: false, .. }));
    let Shape::Path {
        points,
        closed,
        filled,
    } = &marks[3].shape
    else {
        panic!("not a path")
    };
    assert_eq!(
        (points[1].0.at(&[5.0]), *closed, *filled),
        (Some(5.0), true, false)
    );
    assert!(matches!(&marks[4].shape, Shape::Text { text, .. } if text == "A"));
}

/// A readout is the shortest way to compile one formula.
fn formula(text: &str) -> Result<Option<f64>, String> {
    let value = json!({"type":"bars","caption":"c",
        "readouts":[{"label":"l","value":text}],
        "bars":[{"label":"A","value":1},{"label":"B","value":1}]});
    match parse(&value) {
        Ok(visual) => Ok(visual.readouts[0].value.at(&[])),
        // Compiled fine, but has no value.
        Err(why) if why.contains("has no value") => Ok(None),
        Err(why) => Err(why),
    }
}

#[test]
fn formulas_follow_the_usual_rules() {
    for (text, expected) in [
        ("1+2*3", 7.0),
        ("(1+2)*3", 9.0),
        ("10-4-3", 3.0),
        ("16/4/2", 2.0),
        ("-2^2", -4.0),
        ("(-2)^2", 4.0),
        ("2^3^2", 512.0),
        ("2^-1", 0.5),
        ("2*-3", -6.0),
        ("--3", 3.0),
        ("1 - -1", 2.0),
        (".5+1.5", 2.0),
        ("2.5e2", 250.0),
        ("2*e", 2.0 * std::f64::consts::E),
        ("cos(pi)", -1.0),
        ("sin(0)+tan(0)+asin(0)+acos(1)+atan(0)", 0.0),
        ("sqrt(9)+abs(-2)", 5.0),
        ("exp(0)+ln(e)+log10(1000)", 5.0),
        ("floor(1.7)+ceil(1.2)+round(2.5)", 6.0),
        ("min(2, 3)*10+max(2, 3)", 23.0),
    ] {
        let got = formula(text).unwrap().unwrap();
        assert!((got - expected).abs() < 1e-12, "{text} gave {got}");
    }
}

#[test]
fn formulas_without_a_value_give_none() {
    for text in [
        "1/0",
        "0/0",
        "1/(1/0)",
        "sqrt(-1)",
        "ln(0)",
        "asin(2)",
        "min(sqrt(-1), 1)",
        "10^1000",
        "exp(1000)",
        "0^-1",
    ] {
        assert_eq!(formula(text), Ok(None), "{text}");
    }
}

#[test]
fn a_missing_value_gives_none() {
    let visual = accept(plot());
    assert_eq!(visual.readouts[0].value.at(&[]), None);
    assert_eq!(visual.readouts[0].value.at(&[f64::NAN]), None);
}

#[test]
fn bad_formulas_are_refused() {
    for (text, expected) in [
        ("q+1", "unknown name \"q\""),
        ("foo(1)", "unknown name \"foo\""),
        ("NaN", "unknown name \"NaN\""),
        ("inf", "unknown name \"inf\""),
        ("x", "only exists in plot lines"),
        ("2pi", "unexpected \"p\""),
        ("2(3)", "unexpected \"(\""),
        ("1,5", "unexpected \",\""),
        ("+1", "unexpected \"+\""),
        ("2×3", "unexpected \"×\""),
        ("", "ends too early"),
        ("1+", "ends too early"),
        ("(1", "expected \")\""),
        ("sin 1", "expected \"(\""),
        ("min(1)", "expected \",\""),
        ("sin(1,2)", "expected \")\""),
        ("1.2.3", "not a usable number"),
        ("1e999", "not a usable number"),
    ] {
        let why = formula(text).expect_err(text);
        assert!(why.contains(expected), "{text}: {why}");
        assert!(why.starts_with("readouts[0].value: "), "{why}");
    }
}

#[test]
fn formula_limits_hold() {
    let nested = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(formula(&nested(16)), Ok(Some(1.0)));
    assert!(formula(&nested(17)).unwrap_err().contains("nested"));
    assert!(
        formula(&format!("{}1", "-".repeat(17)))
            .unwrap_err()
            .contains("nested")
    );
    assert!(
        formula(&format!("1{}", "^1".repeat(17)))
            .unwrap_err()
            .contains("nested")
    );
    // 32 numbers and 31 additions are 63 terms; one more pair is 65.
    assert_eq!(formula(&vec!["1"; 32].join("+")), Ok(Some(32.0)));
    assert!(
        formula(&vec!["1"; 33].join("+"))
            .unwrap_err()
            .contains("terms")
    );
    assert!(formula(&"1".repeat(201)).unwrap_err().contains("200 bytes"));
}

#[test]
fn hostile_input_is_an_error_not_a_crash() {
    for text in ["(", "-", "sin(", "1^"] {
        assert!(formula(&text.repeat(10_000)).is_err());
    }
    let huge: Vec<Value> = vec![json!({}); 100_000];
    for (base, path) in [
        (plot(), "/controls"),
        (plot(), "/readouts"),
        (plot(), "/lines"),
        (bars(), "/bars"),
        (steps(), "/steps"),
        (map(), "/nodes"),
        (map(), "/links"),
        (table(), "/columns"),
        (table(), "/rows"),
        (table(), "/rows/0"),
        (scene(), "/marks"),
        (scene(), "/marks/3/points"),
    ] {
        reject(with(base.clone(), path, json!(huge)), "must have");
        for wrong in [json!("NaN"), json!(true), json!(7), json!({})] {
            assert!(parse(&with(base.clone(), path, wrong)).is_err(), "{path}");
        }
    }
    for value in [json!(null), json!([]), json!("plot"), json!(3), json!({})] {
        assert!(parse(&value).is_err(), "{value}");
    }
    for wrong in [
        json!("NaN"),
        json!("Infinity"),
        json!("1"),
        json!(null),
        json!([1]),
    ] {
        reject(with(plot(), "/x_min", wrong.clone()), "x_min");
        reject(with(plot(), "/controls/0/max", wrong), "controls[0].max");
    }
    reject(with(bars(), "/bars/0/value", json!([1])), "bars[0].value");
    reject(
        with(scene(), "/marks/0/arrow", json!("yes")),
        "marks[0].arrow",
    );
    reject(
        with(scene(), "/marks/3/points/0", json!([1])),
        "marks[3].points[0]",
    );
}

#[test]
fn missing_fields_are_named() {
    for (base, field) in [
        (plot(), "type"),
        (plot(), "caption"),
        (plot(), "x_min"),
        (plot(), "x_max"),
        (plot(), "lines"),
        (bars(), "bars"),
        (steps(), "steps"),
        (map(), "nodes"),
        (map(), "links"),
        (table(), "columns"),
        (table(), "rows"),
        (scene(), "marks"),
    ] {
        let mut value = base;
        value.as_object_mut().unwrap().remove(field);
        reject(value, &format!("{field} is missing"));
    }
}

#[test]
fn text_limits() {
    reject(with(steps(), "/type", json!("video")), "type must be");
    reject(
        with(steps(), "/caption", json!("  ")),
        "caption must not be blank",
    );
    reject(
        with(steps(), "/caption", json!("é".repeat(161))),
        "caption is longer",
    );
    accept(with(steps(), "/caption", json!("é".repeat(160))));
    reject(
        with(steps(), "/steps/0/label", json!("a".repeat(41))),
        "steps[0].label",
    );
    reject(
        with(steps(), "/steps/0/text", json!("a".repeat(201))),
        "steps[0].text",
    );
    reject(
        with(map(), "/nodes/0/text", json!("a".repeat(201))),
        "nodes[0].text",
    );
    reject(
        with(table(), "/rows/0/1", json!("a".repeat(61))),
        "rows[0][1]",
    );
    reject(with(table(), "/columns/1", json!("")), "columns[1]");
    reject(
        with(bars(), "/unit", json!("a".repeat(9))),
        "unit is longer",
    );
    reject(
        with(scene(), "/marks/4/text", json!("a".repeat(25))),
        "marks[4].text",
    );
}

#[test]
fn count_limits() {
    let repeat = |item: Value, n: usize| json!(vec![item; n]);
    let bar = json!({"label":"A","value":1});
    reject(
        with(bars(), "/bars", repeat(bar.clone(), 1)),
        "bars must have 2 to 8",
    );
    reject(with(bars(), "/bars", repeat(bar, 9)), "bars must have");
    let stage = json!({"label":"A","text":"t"});
    reject(
        with(steps(), "/steps", repeat(stage, 8)),
        "steps must have 2 to 7",
    );
    let line = json!({"label":"A","y":"x"});
    reject(
        with(plot(), "/lines", repeat(line, 4)),
        "lines must have 1 to 3",
    );
    let control = plot()["controls"][0].clone();
    reject(
        with(plot(), "/controls", repeat(control, 3)),
        "controls must have",
    );
    let readout = json!({"label":"A","value":1});
    reject(
        with(plot(), "/readouts", repeat(readout.clone(), 4)),
        "readouts must have",
    );
    reject(
        with(map(), "/links", repeat(map()["links"][0].clone(), 11)),
        "links must have",
    );
    reject(
        with(table(), "/rows", repeat(json!(["a", "b", "c"]), 7)),
        "rows must have",
    );
    reject(
        with(table(), "/rows/0", json!(["a", "b"])),
        "rows[0] must have exactly 3",
    );
    reject(
        with(scene(), "/marks", json!([])),
        "marks must have 1 to 40",
    );
    reject(
        with(scene(), "/marks/3/points", repeat(json!([1, 1]), 61)),
        "points must have",
    );
    for base in [steps(), map(), table()] {
        reject(
            with(base.clone(), "/readouts", json!([readout.clone()])),
            "readouts are not allowed",
        );
        reject(
            with(base.clone(), "/controls", plot()["controls"].clone()),
            "controls are not allowed",
        );
        accept(with(base, "/controls", json!([])));
    }
}

#[test]
fn control_and_range_limits() {
    for name in [
        "x",
        "pi",
        "e",
        "sin",
        "round",
        "max",
        "1a",
        "_a",
        "a-b",
        "ç",
        "abcdefghijklm",
    ] {
        reject(
            with(plot(), "/controls/0/name", json!(name)),
            "controls[0].name",
        );
    }
    reject(with(plot(), "/controls/0/max", json!(1)), "controls[0].max");
    reject(
        with(plot(), "/controls/0/start", json!(21)),
        "controls[0].start",
    );
    for step in [json!(0), json!(-1), json!(20), json!(0.001)] {
        reject(with(plot(), "/controls/0/step", step), "controls[0].step");
    }
    reject(
        with(plot(), "/controls/0/max", json!(1e13)),
        "controls[0].max",
    );
    reject(with(plot(), "/x_max", json!(0)), "x_max must be greater");
    reject(with(bars(), "/bars/0/value", json!(1e13)), "bars[0].value");
    let mut doubled = plot();
    doubled["controls"] = json!([plot()["controls"][0], plot()["controls"][0]]);
    reject(doubled, "repeats another control");
}

#[test]
fn map_links_need_real_different_nodes() {
    reject(
        with(map(), "/links/0/to", json!("lua")),
        "links[0].to is not the id",
    );
    reject(
        with(map(), "/links/0/to", json!("sol")),
        "links[0].to must differ",
    );
    reject(
        with(map(), "/nodes/1/id", json!("sol")),
        "nodes[1].id repeats",
    );
}

#[test]
fn a_visual_means_something_at_the_start() {
    reject(
        with(plot(), "/readouts/0/value", json!("1/(r-10)")),
        "readouts[0].value",
    );
    reject(
        with(bars(), "/bars/1/value", json!("sqrt(k-3)")),
        "bars[1].value",
    );
    reject(
        with(scene(), "/marks/0/x2", json!("1/(c-5)")),
        "marks[0].x2",
    );
    reject(
        with(scene(), "/marks/3/points/1/0", json!("ln(c-5)")),
        "marks[3].points[1][0]",
    );
    reject(
        with(scene(), "/marks/1/r", json!("-c")),
        "marks[1].r must not be negative",
    );
    reject(with(scene(), "/marks/2/w", json!(-1)), "marks[2].w");
    reject(with(scene(), "/marks/2/h", json!("1-c")), "marks[2].h");
    reject(
        with(plot(), "/lines/0/y", json!("sqrt(-1-x)")),
        "lines[0].y",
    );
    // Only the sample at x = 0 has a value, then two of them.
    reject(with(plot(), "/lines/0/y", json!("sqrt(-x)")), "lines[0].y");
    accept(with(plot(), "/lines/0/y", json!("sqrt(0.5-x)")));
}

#[test]
fn variables_are_positional_and_x_comes_last() {
    let mut value = plot();
    value["controls"] = json!([
        {"name":"a","label":"A","min":0,"max":9,"step":1,"start":1},
        {"name":"b","label":"B","min":0,"max":9,"step":1,"start":2}]);
    value["readouts"] = json!([{"label":"l","value":"10*a+b"}]);
    value["lines"] = json!([{"label":"l","y":"100*a+10*b+x"}]);
    let visual = accept(value.clone());
    assert_eq!(visual.start_values(), [1.0, 2.0]);
    assert_eq!(visual.readouts[0].value.at(&[3.0, 4.0]), Some(34.0));
    let Art::Plot(plot) = visual.art else {
        panic!("not a plot")
    };
    assert_eq!(plot.lines[0].y.at(&[3.0, 4.0, 5.0]), Some(345.0));
    assert_eq!(plot.lines[0].y.at(&[3.0, 4.0]), None);
    reject(
        with(value, "/readouts/0/value", json!("x")),
        "only exists in plot lines",
    );
}

#[test]
fn small_slips_are_accepted() {
    let Art::Table(table) = accept(with(table(), "/rows/0/1", json!(2.5))).art else {
        panic!("expected a table");
    };
    assert_eq!(table.rows[0][1], "2.5");
    let mut unnamed = map();
    unnamed["links"][0].as_object_mut().unwrap().remove("label");
    let Art::Map(map) = accept(unnamed).art else {
        panic!("expected a map");
    };
    assert_eq!(map.links[0].label, "");
}

/// The model copies these, so each one has to pass the real parser.
#[test]
fn every_example_in_the_tutor_rules_is_accepted() {
    let rules = include_str!("../src/tutor_rules.md");
    let first = |text: &str| -> Value {
        let mut values = serde_json::Deserializer::from_str(text).into_iter();
        values.next().unwrap().unwrap()
    };
    let examples: Vec<Value> = rules
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .filter(|line| line.starts_with("{\"type\""))
        .map(first)
        .collect();
    assert_eq!(examples.len(), 6, "one for each type");
    for example in &examples {
        accept(example.clone());
    }
    // The sliders and readouts shown separately, added to the plot.
    let mut plot = examples[0].clone();
    for key in ["controls", "readouts"] {
        let start = rules.find(&format!("`\"{key}\":")).unwrap() + 1;
        let end = start + rules[start..].find('`').unwrap();
        let fragment = first(&format!("{{{}}}", &rules[start..end]));
        plot[key] = fragment[key].clone();
    }
    accept(plot);
}
