//! The square of a value on the edge of a structure, and its two terminals (#1098; notation 5 and 2.6). What is expected is worked
//! out by hand from the rule: a square is 12 wide with a terminal 8 from the edge on each side, so its middle is 8 from either. A
//! press on the square takes it, one beside it the terminal of that side, and a wire dropped on it goes to the terminal that takes it.

use super::*;
use crate::menu::{Entry, Target};

/// A loop with each kind of square: a clause, two carries, an outer value, a `collect` and a `last`, whose outputs have the names of
/// outputs of the function; the `collect` is on line 12, the `last` on line 13.
const LOOP: &str = "labcraft 1

use core

fn main(xs: [f64], k: f64) -> (n: i32, all: [f64], top: f64) {
    n, m, all, top = for v in xs, carry n = 0, carry m = 0.0 {
        w = core.mul(v, k)
        t = core.add(w, m)
        next m = t
        next n = core.add(n, 1)
        u = core.neg(t)
        collect w
        last w
    }
}
";

/// A value that enters a `match`, and one that it gives.
const ARMS: &str = "labcraft 1

use core

fn main(c: bool, k: f64) -> (y: f64) {
    y = match c {
        true => {
            t = core.abs(k)
            yield t
        }
        false => yield 1.0
    }
}
";

/// The middle of each square on the edge of a structure; those of the function are in `function_edge`.
fn squares(drawn: &Drawing) -> Vec<Pos2> {
    let mut found: Vec<_> = drawn.ports.iter().filter(|port| port.placed.is_some()).filter_map(|port| port.square).collect();
    found.sort_unstable();
    found.dedup();
    found.into_iter().map(|area| fields::units(area).center()).collect()
}

/// The terminal of the frame of the loop, inside, of this caption.
fn inside(drawn: &Drawing, caption: &str) -> (usize, Pos2) {
    let at = drawn.ports.iter().position(|port| port.frame && port.placed.is_some() && port.caption == caption);
    let at = at.unwrap_or_else(|| panic!("no terminal {caption}"));
    (at, wiring::centre(&drawn.ports[at]))
}

/// The middle of the square of the terminal inside of this caption: 8 out of it.
fn middle(drawn: &Drawing, caption: &str) -> Pos2 {
    let (at, centre) = inside(drawn, caption);
    centre + Vec2::new(if drawn.ports[at].input { 8.0 } else { -8.0 }, 0.0)
}

/// A click on a square selects it alone, whatever a click on a terminal does, and a second click or a drag starts no wire and moves
/// neither the structure nor its edge.
#[test]
fn a_press_on_a_square_takes_the_square_alone() {
    for (text, count, view) in
        [(LOOP, 8, ViewState::default()), (ARMS, 2, ViewState::default()), (ARMS, 2, ViewState { tabs: true, ..ViewState::default() })]
    {
        let drawn = drawing(text, &view);
        let squares = squares(&drawn);
        assert_eq!(squares.len(), count, "{text}");
        for at in squares {
            for click_terminal in [ClickTerminal::SelectThenWire, ClickTerminal::Wire, ClickTerminal::Select] {
                let shown = Shown { click_terminal, ..Shown::default() };
                let (ctx, mut canvas) = canvas_of(&drawn);
                for time in [1.0, 3.0] {
                    click_with(&ctx, &mut canvas, at, time, egui::Modifiers::NONE, &shown);
                    assert!(canvas.square_focus.is_some() && canvas.wiring.is_none(), "{at:?}, {click_terminal:?}, at {time}");
                    assert!(canvas.port_focus.is_none() && canvas.notch_focus.is_none(), "{at:?}, {click_terminal:?}, at {time}");
                }
                frame_shown(&ctx, &mut canvas, 4.0, vec![key(egui::Key::Escape, egui::Modifiers::NONE)], &shown);
                assert!(canvas.square_focus.is_none(), "Escape");
            }
            for held in [egui::Modifiers::NONE, egui::Modifiers::COMMAND, egui::Modifiers::ALT] {
                let (ctx, mut canvas) = canvas_of(&drawn);
                let intents = drag_holding(&ctx, &mut canvas, (at, at + Vec2::new(40.0, 48.0)), 1.0, held, &Shown::default());
                // That of `k`, the one outer value, and those of the outputs slide; another says why it stays. The arms unfolded give them no
                // height (spec 11).
                let in_place = text == LOOP || view.tabs;
                let is_of = |name: &str| {
                    let there = |port: &&labcraft_diagram::Port| port.square.is_some_and(|area| fields::units(area).center() == at);
                    drawn.ports.iter().filter(there).any(|port| port.caption == name)
                };
                let slides = ["input n.k", "output n.all", "output n.top", "input y.k", "output y.y"]
                    .into_iter()
                    .filter(|entry| entry.contains(" n.") == (text == LOOP))
                    .find(|entry| is_of(entry.rsplit('.').next().unwrap_or_default()));
                match intents.as_slice() {
                    [Intent::MoveTerminal { terminal, .. }] => assert_eq!((in_place, slides), (true, Some(terminal.as_str())), "{at:?}, {held:?}"),
                    [Intent::Say(why)] if slides.is_some() => assert!(!in_place && why.to_string().contains("tabs"), "{at:?}, {held:?}: {why}"),
                    [Intent::Say(why)] => {
                        assert!(why.to_string().starts_with("Only the square of an outer value or of an output"), "{at:?}, {held:?}: {why}")
                    }
                    other => panic!("a drag from {at:?}, {held:?}: {other:?}"),
                }
            }
        }
    }
}

/// Beside the square, 7 from its middle, a press takes the terminal of that side.
#[test]
fn a_press_beside_a_square_takes_the_terminal_of_that_side() {
    let drawn = drawing(LOOP, &ViewState::default());
    for caption in ["v", "n", "m", "next n", "next m", "all", "top"] {
        let (terminal, centre) = inside(&drawn, caption);
        let middle = middle(&drawn, caption);
        let to_it = (centre - middle).normalized();
        let outside = drawn.ports[terminal].facing;
        for (side, expected) in [(7.0, Some(terminal)), (-7.0, outside)] {
            let (ctx, mut canvas) = canvas_of(&drawn);
            click_with(&ctx, &mut canvas, middle + to_it * side, 1.0, egui::Modifiers::NONE, &Shown::default());
            assert_eq!((canvas.port_focus, canvas.square_focus), (expected, None), "{caption}, {side}");
        }
    }
}

/// Delete on a square removes the part of the loop that it is, as `structure.remove_part` names it (commands.md 6.7); the only clause
/// stays, and so does a value that passes as it is, and why is said.
#[test]
fn delete_on_a_square_removes_its_part() {
    let drawn = drawing(LOOP, &ViewState::default());
    let removed = |drawn: &Arc<Drawing>, at: Pos2| {
        let (ctx, mut canvas) = canvas_of(drawn);
        click_with(&ctx, &mut canvas, at, 1.0, egui::Modifiers::NONE, &Shown::default());
        canvas.square_in_focus().expect("a square is selected")
    };
    for (caption, part) in [("n", "carry n"), ("next n", "carry n"), ("m", "carry m"), ("all", "collect all"), ("top", "last top")] {
        let (structure, found) = removed(&drawn, middle(&drawn, caption)).unwrap_or_else(|why| panic!("{caption}: {why}"));
        let of = drawn.ports[inside(&drawn, caption).0].placed.unwrap();
        assert_eq!((structure, found.as_str()), (drawn.placed[of].name.clone(), part));
    }
    let why = |drawn: &Arc<Drawing>, at: Pos2| removed(drawn, at).expect_err("nothing is removed").to_string();
    assert!(why(&drawn, middle(&drawn, "v")).contains("only clause"));
    assert!(why(&drawn, middle(&drawn, "k")).starts_with("`k` enters as it is"));
    let arms = drawing(ARMS, &ViewState::default());
    let output_y = arms.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some() && port.value == "y").unwrap();
    let y_square = fields::units(output_y.square.unwrap()).center();
    let k_square = squares(&arms).into_iter().find(|&at| at != y_square).unwrap();
    assert_eq!(removed(&arms, y_square).unwrap(), ("y".to_owned(), "yield y".to_owned()));
    assert!(why(&arms, k_square).starts_with("`k` enters as it is"));
    let unnamed_arms = drawing(&ARMS.replace("-> (y: f64)", "-> ()").replace("    y = match", "    #m: _ = match"), &ViewState::default());
    let unnamed_out = unnamed_arms.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some()).unwrap();
    assert!(why(&unnamed_arms, fields::units(unnamed_out.square.unwrap()).center()).starts_with("This output has no name"));
    // An output bound to `next s` feeds the carry of a loop: Delete removes nothing, without telling the user to name it.
    let next_arms = drawing(
        "labcraft 1\n\nfn main(xs: [f64], c: bool) -> (s: f64) {\n    s = for v in xs, carry s = 0.0 {\n        #step: next s = match c {\n            true => yield v\n            false => yield s\n        }\n    }\n}\n",
        &ViewState::default(),
    );
    let next_out = next_arms.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some() && port.caption == "next s").unwrap();
    assert_eq!(why(&next_arms, fields::units(next_out.square.unwrap()).center()), "`next s` feeds the `next` of a loop: Delete removes nothing");
    // An error on the bottom line of a `handle`: Delete removes that output too.
    let bottom_err = drawing(
        "labcraft 1\n\nfn main(e: error, x: f64) -> (y: f64) {\n    y, out_err = handle e {\n        ok => yield (x, none)\n        _(err) => yield (0.0, err)\n    }\n}\n",
        &ViewState::default(),
    );
    let err_out = bottom_err.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some() && port.value == "out_err").unwrap();
    assert_eq!(removed(&bottom_err, fields::units(err_out.square.unwrap()).center()).unwrap(), ("y".to_owned(), "yield out_err".to_owned()));
    // A `collect` whose output is `_`: no command names it (commands.md 6.7).
    let unnamed = drawing(&LOOP.replace("n, m, all, top", "n, m, _, top").replace("all: [f64], ", ""), &ViewState::default());
    let (_, last) = inside(&unnamed, "top");
    // A place of 24 above that of the `last`.
    assert!(why(&unnamed, last + Vec2::new(8.0, -24.0)).starts_with("This output has no name"));
}

/// The terminal inside of a `collect` or a `last` whose output has the name of an output of the function is named by its line
/// (commands.md 9.2): a click takes it, a wire dropped on it is written there, and so is one dropped on its square.
#[test]
fn the_terminal_inside_of_a_collect_named_as_an_output_of_the_function_is_wired() {
    let drawn = drawing(LOOP, &ViewState::default());
    for (caption, line) in [("all", "@12"), ("top", "@13")] {
        let (terminal, centre) = inside(&drawn, caption);
        assert_eq!(drawn.ports[terminal].name, line);
        for at in [centre, middle(&drawn, caption)] {
            let (ctx, mut canvas) = canvas_of(&drawn);
            let intents = drag_with(&ctx, &mut canvas, (port_of(&drawn, "u", false), at), 1.0, &Shown::default());
            let wired = intents.iter().any(|intent| matches!(intent, Intent::Wire { from, to, .. } if from == "u" && to == line));
            assert!(wired, "{caption}: {intents:?}");
        }
        let (ctx, mut canvas) = canvas_of(&drawn);
        click_with(&ctx, &mut canvas, centre, 1.0, egui::Modifiers::NONE, &Shown::default());
        assert_eq!(canvas.port_focus(), Some((line.to_owned(), true)));
        let wires: Vec<String> = canvas.wires_of_terminal(None).iter().map(ToString::to_string).collect();
        assert_eq!(wires, [format!("w -> {line}")], "what Delete removes");
    }
}

/// The hole of a range, `0..?`, is on its square and has no terminal outside: a wire starts from the part of the square past the edge,
/// which is the `?`, and one dropped there is written. Inside of the edge, a press takes the square, as on the whole of `0..10`, whose
/// bounds a double-click edits.
#[test]
fn the_hole_of_a_range_takes_a_wire() {
    let text = "labcraft 1\n\nuse core\n\nfn main(n: i32) -> (all: [i32]) {\n    c = core.neg(n)\n    all = for i in 0..? {\n        w = core.neg(i)\n        collect w\n    }\n}\n";
    let drawn = drawing(text, &ViewState::default());
    let bound = drawn.ports.iter().find(|port| port.input && !port.frame && port.caption == "i").expect("the bound");
    // The square holds the text of the range, up to 6 inside of the edge: 10 before its right end, past the edge.
    let square = fields::units(bound.square.expect("the square of the range"));
    let hole = Pos2::new(square.max.x - 10.0, square.center().y);
    let output = port_of(&drawn, "c", false);
    // The end, by its place (commands.md 9.2): the `0` stays.
    assert_eq!((bound.name.as_str(), &bound.holds), ("all.i.1", &labcraft_diagram::Holds::Hole));
    let to_the_bound =
        |intents: &[Intent]| intents.iter().any(|intent| matches!(intent, Intent::Wire { from, to, .. } if from == "c" && *to == bound.name));
    for (what, ends) in [("to the hole", (output, hole)), ("from the hole", (hole, output))] {
        let (ctx, mut canvas) = canvas_of(&drawn);
        let intents = drag_with(&ctx, &mut canvas, ends, 1.0, &Shown::default());
        assert!(to_the_bound(&intents), "{what}: {intents:?}");
    }
    let taken = |text: &str, from_the_right: f32| {
        let drawn = drawing(text, &ViewState::default());
        let square = drawn.ports.iter().find(|port| port.part == "in i").and_then(|port| port.square).map(fields::units).unwrap();
        let at = Pos2::new(square.max.x - from_the_right, square.center().y);
        let (ctx, mut canvas) = canvas_of(&drawn);
        click_with(&ctx, &mut canvas, at, 1.0, egui::Modifiers::NONE, &Shown::default());
        (canvas.square_focus.is_some(), canvas.port_focus.is_some())
    };
    let whole = text.replace("0..?", "0..10");
    assert_eq!((taken(text, 3.0), taken(text, 10.0)), ((true, false), (false, true)), "0..?");
    assert_eq!((taken(&whole, 3.0), taken(&whole, 10.0)), ((true, false), (true, false)), "0..10");
}

/// W and Space act on the notch selected as on a terminal in focus: the wire starts from it, and the list of nodes opens for its value.
#[test]
fn the_keys_of_a_terminal_act_on_a_notch() {
    let drawn = drawing(ARMS, &ViewState::default());
    let notch = drawn.ports.iter().find(|port| wiring::is_notch(&drawn, port)).map(wiring::centre).unwrap();
    let shown = Shown::default();
    let (ctx, mut canvas) = canvas_of(&drawn);
    click_with(&ctx, &mut canvas, notch, 1.0, egui::Modifiers::NONE, &shown);
    let of = canvas.terminal_in_focus().expect("Help speaks of its structure");
    assert_eq!((of.node.nodes, of.terminal), (vec!["y".to_owned()], "k".to_owned()));
    let quick = canvas.quick_insert(&shown, false, None).expect("the list of Space");
    assert!(matches!(&quick.source, Source::Terminal { name, .. } if name == "k"), "{:?}", quick.source);
    assert!(canvas.start_wire(&shown));
    let wiring = canvas.wiring.as_ref().unwrap();
    assert_eq!((drawn.ports[wiring.from].name.as_str(), wiring.start), ("k", Some(notch)));
}

/// A screen reader hears what gives the value of a notch, which has its wire, and not that it has none.
#[test]
fn a_notch_is_described_as_wired() {
    let drawn = drawing(ARMS, &ViewState::default());
    let notch = drawn.ports.iter().find(|port| wiring::is_notch(&drawn, port)).unwrap();
    assert_eq!(describe_port(&drawn, notch, "y"), "input k of y, f64, wired from k");
}

/// The tooltip of a square says what the structure does with the value; that of the terminal outside of a clause names the array that
/// enters, not its element.
#[test]
fn a_square_and_the_terminal_outside_of_a_clause_say_what_they_are() {
    let drawn = drawing(LOOP, &ViewState::default());
    let said = |at: Pos2| {
        let taken = wiring::square_at(&drawn, at, &|_| true).map(crate::lit::Clicked::Square).expect("a square");
        crate::lit::terminal_hint(&drawn, &taken, &|_| true)
    };
    for (caption, text) in
        [("v", "clause v"), ("n", "carry n"), ("next n", "carry n"), ("k", "outer value k"), ("all", "collect all"), ("top", "last top")]
    {
        assert_eq!(said(middle(&drawn, caption)).as_deref(), Some(text));
    }
    let outside = drawn.ports[inside(&drawn, "v").0].facing.unwrap();
    let hint = crate::lit::terminal_hint(&drawn, &crate::lit::Clicked::Terminal(outside), &|_| true);
    assert_eq!(hint.as_deref(), Some("xs: [f64]"));
    // An array and a range written there: as the text writes them.
    for (source, ty) in [("[k, 2.0]", "[f64]"), ("a..b", "i32")] {
        let text = format!(
            "labcraft 1\n\nuse core\n\nfn main(k: f64, a: i32, b: i32) -> (c: f64) {{\n    c = for v in {source} {{\n        w = core.abs(k)\n        last w\n    }}\n}}\n"
        );
        let drawn = drawing(&text, &ViewState::default());
        let outside = drawn.ports[inside(&drawn, "v").0].facing.unwrap();
        let hint = crate::lit::terminal_hint(&drawn, &crate::lit::Clicked::Terminal(outside), &|_| true);
        assert_eq!(hint, Some(format!("{source}: {ty}")));
    }
}

/// The menu of a square has what its part can become and what Delete does, with its key, then its structure; that of a value that
/// passes as it is, its structure alone.
#[test]
fn the_menu_of_a_square_is_that_of_its_part() {
    let drawn = drawing(LOOP, &ViewState::default());
    let (target, menu) = menus::right_clicked(&drawn, middle(&drawn, "all"));
    assert!(matches!(target, Target::Square(_)), "{target:?}");
    let own: Vec<(Entry, Option<Entry>)> = menu[0].iter().map(|line| (line.entry, line.key)).collect();
    assert_eq!(own.last(), Some(&(Entry::RemoveCollect, Some(Entry::Delete))), "{own:?}");
    assert_eq!(
        own.iter().map(|(entry, _)| *entry).collect::<Vec<_>>(),
        [Entry::MakeCarry, Entry::MakeLast, Entry::RemovePlace, Entry::RemoveCollect]
    );
    let arms = drawing(ARMS, &ViewState::default());
    let output_y = arms.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some() && port.value == "y").unwrap();
    let y_square = fields::units(output_y.square.unwrap()).center();
    let k_square = squares(&arms).into_iter().find(|&at| at != y_square).unwrap();
    let (_, k_menu) = menus::right_clicked(&arms, k_square);
    assert!(k_menu[0].is_empty() && k_menu[1][0].entry == Entry::OfNode, "{k_menu:?}");
    let (_, y_menu) = menus::right_clicked(&arms, y_square);
    let y_own: Vec<(Entry, Option<Entry>)> = y_menu[0].iter().map(|line| (line.entry, line.key)).collect();
    assert_eq!(y_own, [(Entry::RemoveOutput, Some(Entry::Delete))], "{y_own:?}");
    let (_, y_term_menu) = menus::right_clicked(&arms, wiring::centre(output_y));
    assert!(
        y_term_menu[0].iter().any(|line| line.entry == Entry::RemoveOutput && line.value == "y" && line.key != Some(Entry::Delete)),
        "terminal menu must offer Remove output without Delete shortcut: {y_term_menu:?}"
    );
}

/// A `collect` and a `last` that their lines name: a line added above moves both, so that the name of the one is now the other's. A
/// wire under way from the `last`, and its terminal in focus, stay those of the `last`.
#[test]
fn a_gather_named_by_its_line_is_found_again_when_the_lines_move() {
    let drawn = drawing(LOOP, &ViewState::default());
    let moved = drawing(&LOOP.replace("        w = core.mul", "        z = core.abs(v)\n        w = core.mul"), &ViewState::default());
    let (last, at) = inside(&drawn, "top");
    let (last_moved, _) = inside(&moved, "top");
    assert_eq!((drawn.ports[last].name.as_str(), moved.ports[inside(&moved, "all").0].name.as_str()), ("@13", "@13"));
    for click_terminal in [ClickTerminal::SelectThenWire, ClickTerminal::Wire] {
        let (ctx, mut canvas) = canvas_of(&drawn);
        click_with(&ctx, &mut canvas, at, 1.0, egui::Modifiers::NONE, &Shown { click_terminal, ..Shown::default() });
        canvas.set_drawing(moved.clone(), false);
        let found = canvas.wiring.as_ref().map(|wiring| wiring.from).or(canvas.port_focus);
        assert_eq!(found, Some(last_moved), "{click_terminal:?}");
    }
}

/// The menu of a square stays open over a new drawing that still has it, as that of a terminal, and closes with it.
#[test]
fn the_menu_of_a_square_stays_open_over_a_new_drawing() {
    let drawn = drawing(LOOP, &ViewState::default());
    let at = middle(&drawn, "all");
    for (text, stays) in [
        (LOOP.replace("        w = core.mul", "        z = core.abs(v)\n        w = core.mul"), true),
        (LOOP.replace("        collect w\n", "").replace("n, m, all, top", "n, m, top"), false),
    ] {
        let shown = Shown::default();
        let (ctx, mut canvas) = canvas_of(&drawn);
        right_click(&ctx, &mut canvas, at, 0.1);
        assert!(canvas.menu.is_some());
        canvas.set_drawing(drawing(&text, &ViewState::default()), false);
        for time in [0.4, 0.45, 0.5] {
            frame_shown(&ctx, &mut canvas, time, Vec::new(), &shown);
        }
        assert_eq!(canvas.menu.is_some(), stays, "{text}");
    }
}

/// The answer to a click on a node that comes after the click on a square does not take the square away: the empty selection that the
/// second click asked for is still on its way.
#[test]
fn a_late_answer_leaves_the_square_selected() {
    let drawn = drawing(LOOP, &ViewState::default());
    let (ctx, mut canvas) = canvas_of(&drawn);
    let mut shown = Shown::default();
    let first = click_with(&ctx, &mut canvas, centre_of(&drawn, "w"), 1.0, egui::Modifiers::NONE, &shown).1;
    let node = first.into_iter().find_map(|intent| if let Intent::Select(selection) = intent { Some(selection) } else { None }).unwrap();
    click_with(&ctx, &mut canvas, middle(&drawn, "all"), 2.0, egui::Modifiers::NONE, &shown);
    for (time, selection) in [(3.0, node), (3.1, Selection::default())] {
        shown.selection = selection;
        frame_shown(&ctx, &mut canvas, time, Vec::new(), &shown);
        assert!(canvas.square_focus.is_some(), "at {time}");
    }
}

/// W on a notch, then Space: the node falls beside the notch, as with Space alone, not beside the input that gives the value.
#[test]
fn space_after_w_on_a_notch_falls_beside_it() {
    let drawn = drawing(ARMS, &ViewState::default());
    let notch = drawn.ports.iter().find(|port| wiring::is_notch(&drawn, port)).map(wiring::centre).unwrap();
    let shown = Shown::default();
    let place = |w: bool| {
        let (ctx, mut canvas) = canvas_of(&drawn);
        click_with(&ctx, &mut canvas, notch, 1.0, egui::Modifiers::NONE, &shown);
        assert!(!w || canvas.start_wire(&shown));
        canvas.quick_insert(&shown, false, None).map(|quick| (quick.at, quick.screen)).unwrap()
    };
    assert_eq!(place(true), place(false));
}

/// What a `collect` and a `last` take when their output is an output of the function, whose type is declared: an array keeps the type
/// of its elements (spec 6.2), so a `u8` does not go to a `[u16]`; alone, it becomes a `u16` (spec 3.3). A hole takes no more.
#[test]
fn a_gather_of_an_output_of_the_function_takes_its_declared_type() {
    for collected in ["b", "?"] {
        let text = format!(
            "labcraft 1\n\nuse core\n\nfn main(xs: [u16], a: u8, b: u16) -> (all: [u16], top: u16) {{\n    all, top = for v in xs {{\n        collect {collected}\n        last v\n    }}\n}}\n"
        );
        let drawn = drawing(&text, &ViewState::default());
        let said = |value: &str, caption: &str| {
            let from = drawn.ports.iter().position(|port| !port.input && port.name == value).unwrap();
            match labcraft_diagram::wiring(&drawn, from)[inside(&drawn, caption).0].clone().expect("a verdict") {
                labcraft_diagram::Verdict::Takes { .. } => None,
                labcraft_diagram::Verdict::Refused { refusal, .. } => Some(refusal.message),
            }
        };
        assert_eq!((said("a", "all"), said("b", "all")), (Some("`[u8]` where `[u16]` is expected".to_owned()), None), "{collected}");
        assert_eq!((said("a", "top"), said("b", "top")), (None, None), "{collected}");
    }
}

/// The menu of the square of an outer value gives its height back to the placement: greyed without an entry, and on one that nothing reads,
/// which its entry alone keeps. Its tooltip says the entry.
#[test]
fn the_square_of_an_outer_value_says_its_entry() {
    let unread = LOOP.replace("core.mul(v, k)", "core.mul(v, 2.0)");
    for (text, entry, offered) in [(LOOP, "", false), (LOOP, "input n.k at 200", true), (unread.as_str(), "input n.k at 200", false)] {
        // The loop has four outputs: a label names it.
        let text = text.replace("    n, m, all, top = for", "    #sum: n, m, all, top = for");
        let entry = entry.replace("n.k", "#sum.k");
        let layout = if entry.is_empty() { String::new() } else { format!("\nlayout {{\n    {entry}\n}}\n") };
        let drawn = drawing(&format!("{text}{layout}"), &ViewState::default());
        let at = middle(&drawn, "k");
        let (_, menu) = menus::right_clicked(&drawn, at);
        let free = menu[0].iter().find(|line| line.entry == Entry::RemovePlace).expect("the entry");
        assert_eq!(free.why.is_none(), offered, "{entry}: {:?}", free.why);
        let square = wiring::square_at(&drawn, at, &|_| true).expect("the square");
        let said = crate::parts::square_says(&drawn, square).expect("its tooltip");
        let fixed = if entry.is_empty() { String::new() } else { format!("\nHeight fixed (`{entry}` in `layout`)") };
        assert_eq!(said, format!("outer value k{fixed}"));
    }
}

/// So does that of an output, by either of its terminals; not that of a carry.
#[test]
fn the_square_of_an_output_says_its_entry() {
    for (text, structure, name, kind) in [(LOOP, "#sum", "all", "collect all"), (LOOP, "#sum", "top", "last top"), (ARMS, "#sum", "y", "output y")] {
        let text = text.replace("    n, m, all, top = for", "    #sum: n, m, all, top = for").replace("    y = match", "    #sum: y = match");
        let entry = format!("output {structure}.{name} at 200");
        for layout in [String::new(), format!("\nlayout {{\n    {entry}\n}}\n")] {
            let drawn = drawing(&format!("{text}{layout}"), &ViewState { tabs: true, ..ViewState::default() });
            let square = drawn.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some() && port.value == name);
            let at = fields::units(square.and_then(|port| port.square).expect("its square")).center();
            let (_, menu) = menus::right_clicked(&drawn, at);
            let free = menu[0].iter().find(|line| line.entry == Entry::RemovePlace).expect("the entry");
            assert_eq!(free.why.is_none(), !layout.is_empty(), "{entry}: {:?}", free.why);
            let square = wiring::square_at(&drawn, at, &|_| true).expect("the square");
            let fixed = if layout.is_empty() { String::new() } else { format!("\nHeight fixed (`{entry}` in `layout`)") };
            assert_eq!(crate::parts::square_says(&drawn, square), Some(format!("{kind}{fixed}")));
        }
    }
    let drawn = drawing(LOOP, &ViewState::default());
    let (_, menu) = menus::right_clicked(&drawn, middle(&drawn, "next m"));
    assert!(menu[0].iter().all(|line| line.entry != Entry::RemovePlace), "a carry");
}

/// A new drawing that comes during the drag has the square elsewhere, 56 lower: the drag goes on from the press, so a drop where it was pressed
/// writes that height, 96, and one where the drawing now has it writes nothing.
#[test]
fn a_square_dragged_goes_on_over_a_new_drawing() {
    let at = |terminal: &str, y: i64| {
        let text = format!(
            "labcraft 1\n\nuse core\n\nfn main(xs: [f64], k: f64) -> (out: [f64]) {{\n    out = for v in xs {{\n        w = core.mul(v, k)\n        collect w\n    }}\n}}\n\nlayout {{\n    frame out size (240, 240)\n    {terminal} at {y}\n    node out at (120, 40)\n}}\n"
        );
        drawing(&text, &ViewState::default())
    };
    let drops = [(0.0, Some(96)), (56.0, None), (72.0, Some(168))];
    for (terminal, (by, asked)) in ["input out.k", "output out.out"].into_iter().flat_map(|terminal| drops.map(|drop| (terminal, drop))) {
        let drawn = at(terminal, 96);
        let (ctx, mut canvas) = canvas_of(&drawn);
        let shown = Shown::default();
        let from = middle(&drawn, terminal.rsplit('.').next().unwrap());
        let button =
            |at, pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame_shown(&ctx, &mut canvas, 1.0, vec![egui::Event::PointerMoved(from), button(from, true)], &shown);
        let moved = |by: f32| egui::Event::PointerMoved(from + Vec2::new(0.0, by));
        frame_shown(&ctx, &mut canvas, 1.1, vec![moved(16.0)], &shown);
        frame_shown(&ctx, &mut canvas, 1.2, vec![moved(32.0)], &shown);
        canvas.set_drawing(at(terminal, 152), false);
        // The canvas follows what the new drawing shifts: here nothing.
        frame_shown(&ctx, &mut canvas, 1.3, vec![moved(by)], &shown);
        let (_, _, intents) = frame_shown(&ctx, &mut canvas, 1.4, vec![moved(by), button(from + Vec2::new(0.0, by), false)], &shown);
        let expected: Vec<Intent> = asked.map(|y| Intent::MoveTerminal { terminal: terminal.to_owned(), y }).into_iter().collect();
        assert_eq!(intents, expected, "{terminal}, a drop {by} below the press");
    }
}

/// Notation 2.6: Ctrl and Up or Down on a selected square of a structure slide it by 8 (64 with Shift) inside its edge,
/// skipping neighbours, batching consecutive presses into one `terminal.move`, keeping the square selected after a redraw,
/// doing nothing on Left/Right or at the bounds, and explaining why a clause does not slide.
#[test]
fn ctrl_and_up_or_down_slide_a_selected_square_on_a_structure() {
    let for_at = |extra_layout: &str| {
        let text = format!(
            "labcraft 1\n\nuse core\n\nfn main(xs: [f64], k: f64, m: f64) -> (out: [f64]) {{\n    out = for v in xs {{\n        a = core.mul(v, k)\n        b = core.add(a, m)\n        collect b\n    }}\n}}\n\nlayout {{\n    frame out size (240, 240)\n    node out at (120, 40)\n{extra_layout}}}\n"
        );
        drawing(&text, &ViewState::default())
    };
    let click = |at: Pos2| {
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE },
            egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE },
        ]
    };
    let key = |k: egui::Key, shift: bool| {
        let modifiers = egui::Modifiers { command: true, ctrl: true, shift, ..egui::Modifiers::NONE };
        vec![egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers }]
    };

    // 1. Both a notch (`input out.k`) and an output (`output out.out`): two Ctrl+Down presses ask for one
    //    `terminal.move` 16 lower, and after a redraw the square stays selected so one more press moves it again.
    for (terminal, label) in [("input out.k", "k"), ("output out.out", "out")] {
        let drawn = for_at(&format!("    {terminal} at 96\n    input out.m at 200\n"));
        let (ctx, mut canvas) = canvas_of(&drawn);
        let shown = Shown::default();
        let pos = middle(&drawn, label);
        let expected_before = wiring::square_at(&drawn, pos, &|_| true).expect("square before");
        frame_shown(&ctx, &mut canvas, 1.0, click(pos), &shown);
        assert_eq!(canvas.square_focus, Some(expected_before), "{terminal} should be selected after click");

        // Left and Right do nothing.
        let (_, _, left) = frame_shown(&ctx, &mut canvas, 1.1, key(egui::Key::ArrowLeft, false), &shown);
        let (_, _, right) = frame_shown(&ctx, &mut canvas, 1.2, key(egui::Key::ArrowRight, false), &shown);
        assert!(left.is_empty() && right.is_empty(), "{terminal}: Left/Right must do nothing");

        // Two Ctrl+Down presses are one run -> one `terminal.move` at 96 + 16 = 112 once a second elapses.
        let (_, _, p1) = frame_shown(&ctx, &mut canvas, 1.3, key(egui::Key::ArrowDown, false), &shown);
        let (_, _, p2) = frame_shown(&ctx, &mut canvas, 1.4, key(egui::Key::ArrowDown, false), &shown);
        assert!(p1.is_empty() && p2.is_empty());
        let (_, _, after_pause) = frame_shown(&ctx, &mut canvas, 2.6, vec![], &shown);
        assert_eq!(after_pause, vec![Intent::MoveTerminal { terminal: terminal.to_owned(), y: 112 }], "{terminal}");

        // After redraw with the new height, the exact same square stays selected and one more press moves it again (112 -> 120).
        let moved = for_at(&format!("    {terminal} at 112\n    input out.m at 200\n"));
        let expected_after = wiring::square_at(&moved, middle(&moved, label), &|_| true).expect("square after");
        canvas.set_drawing(moved, false);
        assert_eq!(canvas.square_focus, Some(expected_after), "{terminal} must stay selected after redraw");
        frame_shown(&ctx, &mut canvas, 3.0, key(egui::Key::ArrowDown, false), &shown);
        let (_, _, next_move) = frame_shown(&ctx, &mut canvas, 4.2, vec![], &shown);
        assert_eq!(next_move, vec![Intent::MoveTerminal { terminal: terminal.to_owned(), y: 120 }], "{terminal}");
    }

    // 2. Neighbour in the way: k at 96, m at 120 -> Ctrl+Down skips past m (24 clearance) to 144;
    //    Shift+Down moves by 64 (144 -> 208); another key (Tab) ends the run; click ends a run too.
    let drawn = for_at("    input out.k at 96\n    input out.m at 120\n");
    let (ctx, mut canvas) = canvas_of(&drawn);
    let shown = Shown::default();
    frame_shown(&ctx, &mut canvas, 1.0, click(middle(&drawn, "k")), &shown);
    frame_shown(&ctx, &mut canvas, 1.1, key(egui::Key::ArrowDown, false), &shown);
    // Ended by another key (Tab): 96 skips 120 to 144.
    let tab = vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }];
    let (_, _, by_tab) = frame_shown(&ctx, &mut canvas, 1.2, tab, &shown);
    assert!(by_tab.contains(&Intent::MoveTerminal { terminal: "input out.k".to_owned(), y: 144 }), "{by_tab:?}");

    // Shift+Down from 144 moves by 64 to 208; a click outside ends the run.
    let drawn2 = for_at("    input out.k at 144\n    input out.m at 120\n");
    let (ctx, mut canvas) = canvas_of(&drawn2);
    frame_shown(&ctx, &mut canvas, 1.0, click(middle(&drawn2, "k")), &shown);
    frame_shown(&ctx, &mut canvas, 1.1, key(egui::Key::ArrowDown, true), &shown);
    let (_, _, by_click) = frame_shown(&ctx, &mut canvas, 1.2, click(Pos2::new(10.0, 10.0)), &shown);
    assert!(by_click.contains(&Intent::MoveTerminal { terminal: "input out.k".to_owned(), y: 208 }), "{by_click:?}");

    // 3. At the top (64, half a place under header + tabs of a `match` in tabs) and at the bottom (224) of the edge:
    //    stays, and nothing is written.
    let tabs = ViewState { tabs: true, ..ViewState::default() };
    let at_top = drawing(&format!("{ARMS}\nlayout {{\n    frame y size (240, 240)\n    output y.y at 64\n}}\n"), &tabs);
    let top_square = at_top.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some() && port.value == "y").unwrap();
    let top_pos = fields::units(top_square.square.unwrap()).center();
    let (ctx, mut canvas) = canvas_of(&at_top);
    frame_shown(&ctx, &mut canvas, 1.0, click(top_pos), &shown);
    frame_shown(&ctx, &mut canvas, 1.1, key(egui::Key::ArrowUp, false), &shown);
    let (_, _, at_top_done) = frame_shown(&ctx, &mut canvas, 2.5, vec![], &shown);
    assert!(at_top_done.is_empty(), "at top of edge nothing should be written: {at_top_done:?}");

    let at_bot = drawing(&format!("{ARMS}\nlayout {{\n    frame y size (240, 240)\n    output y.y at 224\n}}\n"), &tabs);
    let bot_square = at_bot.ports.iter().find(|port| !port.input && !port.frame && port.placed.is_some() && port.value == "y").unwrap();
    let bot_pos = fields::units(bot_square.square.unwrap()).center();
    let (ctx, mut canvas) = canvas_of(&at_bot);
    frame_shown(&ctx, &mut canvas, 1.0, click(bot_pos), &shown);
    frame_shown(&ctx, &mut canvas, 1.1, key(egui::Key::ArrowDown, false), &shown);
    let (_, _, at_bot_done) = frame_shown(&ctx, &mut canvas, 2.5, vec![], &shown);
    assert!(at_bot_done.is_empty(), "at bottom of edge nothing should be written: {at_bot_done:?}");

    // 4. A clause (`v` of `for v in xs`): nothing moves, and the status bar says why.
    let drawn_clause = for_at("");
    let (ctx, mut canvas) = canvas_of(&drawn_clause);
    frame_shown(&ctx, &mut canvas, 1.0, click(middle(&drawn_clause, "v")), &shown);
    let (_, _, clause_intents) = frame_shown(&ctx, &mut canvas, 1.1, key(egui::Key::ArrowDown, false), &shown);
    assert!(
        clause_intents.iter().any(|intent| matches!(intent, Intent::Say(_)))
            && clause_intents.iter().all(|intent| !matches!(intent, Intent::MoveTerminal { .. })),
        "clause must explain why it does not slide: {clause_intents:?}"
    );
}

/// Two arms each holding `s = for v in xs`: both loops are named by their line (`@…`). Adding lines above so the
/// first loop takes the second loop's old line number keeps both the selected square and an in-flight slide run on
/// the second loop (`y:2/s`), never jumping to `y:1/s`.
#[test]
fn a_selected_square_and_run_stay_on_the_same_loop_when_lines_move() {
    let program = |prefix: &str| {
        format!(
            "labcraft 1\n\nuse core\n\nfn main(c: bool, xs: [f64]) -> (y: [f64]) {{\n{prefix}    y = match c {{\n        true => {{\n            s = for v in xs {{\n                a = core.abs(v)\n                collect a\n            }}\n            yield s\n        }}\n        false => {{\n            s = for v in xs {{\n                a = core.neg(v)\n                collect a\n            }}\n            yield s\n        }}\n    }}\n}}\n"
        )
    };
    let before = drawing(&program(""), &ViewState::default());
    // 7 blank lines above the `match` move the first loop (`y:1/s`) onto the second loop's old line number.
    let after = drawing(&program("\n\n\n\n\n\n\n"), &ViewState::default());
    let collect_of = |drawn: &Drawing, key: &str| {
        let placed = drawn.placed.iter().position(|node| node.key == key).unwrap_or_else(|| panic!("no {key}"));
        let at = drawn
            .ports
            .iter()
            .position(|port| port.placed == Some(placed) && port.part == "collect s")
            .unwrap_or_else(|| panic!("no collect on {key}"));
        let centre = fields::units(drawn.ports[at].square.expect("square")).center();
        (placed, at, centre)
    };
    let (first_after, _, _) = collect_of(&after, "y:1/s");
    let (second_before, second_port_before, second_pos) = collect_of(&before, "y:2/s");
    let (second_after, second_port_after, _) = collect_of(&after, "y:2/s");
    // Confirm the line-number collision exists in the test setup.
    assert_eq!(before.placed[second_before].name, after.placed[first_after].name);
    assert_ne!(before.placed[second_before].name, after.placed[second_after].name);

    let shown = Shown::default();
    let ctrl_down = vec![egui::Event::Key {
        key: egui::Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers { command: true, ctrl: true, ..egui::Modifiers::NONE },
    }];

    // 1. Selected square stays on `y:2/s` after the lines shift.
    let (ctx, mut canvas) = canvas_of(&before);
    click_with(&ctx, &mut canvas, second_pos, 1.0, egui::Modifiers::NONE, &shown);
    assert_eq!(canvas.square_focus, Some(second_port_before));
    canvas.set_drawing(after.clone(), false);
    assert_eq!(canvas.square_focus, Some(second_port_after));

    // 2. An in-flight Ctrl+Down run stays on `y:2/s` and writes `terminal.move` for `y:2/s`'s new line.
    let (ctx, mut canvas) = canvas_of(&before);
    click_with(&ctx, &mut canvas, second_pos, 1.0, egui::Modifiers::NONE, &shown);
    frame_shown(&ctx, &mut canvas, 1.1, ctrl_down, &shown);
    canvas.set_drawing(after.clone(), false);
    assert_eq!(canvas.square_focus, Some(second_port_after));
    let (_, _, intents) = frame_shown(&ctx, &mut canvas, 2.5, vec![], &shown);
    let expected_terminal = format!("output {}.s", after.placed[second_after].name);
    assert!(
        matches!(intents.as_slice(), [Intent::MoveTerminal { terminal, .. }] if *terminal == expected_terminal),
        "expected {expected_terminal}, got {intents:?}"
    );
}

/// Selecting the left square of a carry (represented by its terminal inside, `frame == true, input == false`) stays on
/// the left square across a redraw and never jumps to the right-edge output (`frame == false, input == false`).
#[test]
fn the_left_square_of_a_carry_stays_on_the_left_edge_across_a_redraw() {
    let program = |extra: &str| {
        format!(
            "labcraft 1\n\nuse core\n\nfn main(xs: [f64]) -> (y: f64) {{\n{extra}    y = for v in xs, carry y = 0.0 {{\n        t = core.add(y, v)\n        next y = t\n    }}\n}}\n"
        )
    };
    let before = drawing(&program(""), &ViewState::default());
    let after = drawing(&program("    u = core.abs(1.0)\n"), &ViewState::default());
    let left_carry = |drawn: &Drawing| {
        drawn.ports.iter().position(|port| port.frame && !port.input && port.placed.is_some() && port.caption == "y").expect("left carry square")
    };
    let port_before = left_carry(&before);
    let port_after = left_carry(&after);
    let pos = fields::units(before.ports[port_before].square.expect("square")).center();

    let (ctx, mut canvas) = canvas_of(&before);
    click_with(&ctx, &mut canvas, pos, 1.0, egui::Modifiers::NONE, &Shown::default());
    assert_eq!(canvas.square_focus, Some(port_before));
    canvas.set_drawing(after.clone(), false);
    assert_eq!(canvas.square_focus, Some(port_after));
    let focused = &after.ports[canvas.square_focus.unwrap()];
    assert!(focused.frame && !focused.input, "must stay on the left carry square, not the right output");
}

/// When `terminal.move` gives a previously unnamed structure a label after the first press, the square stays selected
/// on that newly labelled structure (even when another unnamed structure shifts onto its old `~1` key) so a second
/// press moves it again.
#[test]
fn an_unnamed_structure_keeps_its_selected_square_after_its_first_move() {
    let program = |label: &str, layout: &str| {
        format!(
            "labcraft 1\n\nuse core\n\nfn main(xs: [f64], k: f64) -> () {{\n    {label}_ = for v in xs {{\n        a = core.mul(v, k)\n        collect a\n    }}\n    _ = for v in xs {{\n        b = core.mul(v, k)\n        collect b\n    }}\n}}\n{layout}"
        )
    };
    let before = drawing(&program("", ""), &ViewState::default());
    let first_loop = before.placed.iter().position(|node| node.key == "~1").expect("first unnamed loop");
    let notch_before = before
        .ports
        .iter()
        .position(|port| port.placed == Some(first_loop) && wiring::is_notch(&before, port) && port.caption == "k")
        .expect("notch k on first loop");
    let pos = fields::units(before.ports[notch_before].square.expect("square")).center();

    let shown = Shown::default();
    let ctrl_down = vec![egui::Event::Key {
        key: egui::Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers { command: true, ctrl: true, ..egui::Modifiers::NONE },
    }];
    let (ctx, mut canvas) = canvas_of(&before);
    click_with(&ctx, &mut canvas, pos, 1.0, egui::Modifiers::NONE, &shown);
    assert_eq!(canvas.square_focus, Some(notch_before));
    frame_shown(&ctx, &mut canvas, 1.1, ctrl_down.clone(), &shown);
    let (_, _, first_move) = frame_shown(&ctx, &mut canvas, 2.5, vec![], &shown);
    let first_y = match first_move.as_slice() {
        [Intent::MoveTerminal { terminal, y }] if terminal == &format!("input {}.k", before.placed[first_loop].name) => *y,
        other => panic!("expected first move on unnamed loop, got {other:?}"),
    };

    // Host applies `terminal.move`: gives the first loop `#scan:` and writes `input #scan.k at first_y`.
    // The second unnamed loop shifts from `~2` to `~1`.
    let after = drawing(&program("#scan: ", &format!("\nlayout {{\n    input #scan.k at {first_y}\n}}\n")), &ViewState::default());
    let labelled = after.placed.iter().position(|node| node.key == "#scan").expect("labelled loop");
    let notch_after = after
        .ports
        .iter()
        .position(|port| port.placed == Some(labelled) && wiring::is_notch(&after, port) && port.caption == "k")
        .expect("notch k on #scan");

    canvas.set_drawing(after, false);
    assert_eq!(canvas.square_focus, Some(notch_after), "must stay on #scan, not jump to the second unnamed loop");

    // Second Ctrl+Down press moves `#scan.k` again.
    frame_shown(&ctx, &mut canvas, 3.0, ctrl_down, &shown);
    let (_, _, second_move) = frame_shown(&ctx, &mut canvas, 4.5, vec![], &shown);
    assert_eq!(second_move, vec![Intent::MoveTerminal { terminal: "input #scan.k".to_owned(), y: first_y + 8 }]);
}

/// While a selected square slides via Ctrl+Up/Down, only the moving outline is drawn (not a second outline at the old
/// height from `square_focus`).
#[test]
fn only_one_selection_outline_is_drawn_while_a_square_slides() {
    let text = "labcraft 1\n\nuse core\n\nfn main(xs: [f64], k: f64) -> (out: [f64]) {\n    out = for v in xs {\n        w = core.mul(v, k)\n        collect w\n    }\n}\n\nlayout {\n    frame out size (240, 240)\n    input out.k at 96\n    output out.out at 96\n    node out at (120, 40)\n}\n";
    let drawn = drawing(text, &ViewState::default());
    let select_color = Theme::Light.color("select.stroke");
    let outlines = |shapes: &[egui::epaint::ClippedShape]| -> Vec<Rect> {
        shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.stroke.color == select_color && rect.stroke.width > 0.0 && rect.fill == egui::Color32::TRANSPARENT =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect()
    };
    let ctrl_down = vec![egui::Event::Key {
        key: egui::Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers { command: true, ctrl: true, ..egui::Modifiers::NONE },
    }];
    let shown = Shown::default();
    for label in ["k", "out"] {
        let (ctx, mut canvas) = canvas_of(&drawn);
        click_with(&ctx, &mut canvas, middle(&drawn, label), 1.0, egui::Modifiers::NONE, &shown);
        // Move pointer off the square so hover does not draw anything extra.
        let (before_shapes, _, _) = frame_shown(&ctx, &mut canvas, 1.2, vec![egui::Event::PointerMoved(Pos2::new(5.0, 5.0))], &shown);
        let before_rects = outlines(&before_shapes);
        assert_eq!(before_rects.len(), 1, "{label}: one outline before sliding");
        let (during_shapes, _, _) = frame_shown(&ctx, &mut canvas, 1.3, ctrl_down.clone(), &shown);
        let during_rects = outlines(&during_shapes);
        assert_eq!(during_rects.len(), 1, "{label}: only one outline during slide, not two: {during_rects:?}");
        assert!(during_rects[0].center().y > before_rects[0].center().y, "{label}: moving outline must be lower than before");
    }
}

/// A new drawing arriving during a Ctrl+Down run re-seats the target onto the nearest free place within the new edge
/// bounds when another square moved onto the target height or the structure shrank.
#[test]
fn a_new_drawing_during_a_run_keeps_the_square_free_and_within_its_edge() {
    let for_at = |height: i64, extra_layout: &str| {
        let text = format!(
            "labcraft 1\n\nuse core\n\nfn main(xs: [f64], k: f64, m: f64) -> (out: [f64]) {{\n    out = for v in xs {{\n        a = core.mul(v, k)\n        b = core.add(a, m)\n        collect b\n    }}\n}}\n\nlayout {{\n    frame out size (240, {height})\n    node out at (120, 40)\n{extra_layout}}}\n"
        );
        drawing(&text, &ViewState::default())
    };
    let shown = Shown::default();
    let ctrl_down = |shift: bool| {
        vec![egui::Event::Key {
            key: egui::Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers { command: true, ctrl: true, shift, ..egui::Modifiers::NONE },
        }]
    };

    // 1. Neighbour `m` moves onto `k`'s target height (112) during the run: `k` moves to the nearest free place, not 112.
    let before = for_at(240, "    input out.k at 96\n    input out.m at 200\n");
    let (ctx, mut canvas) = canvas_of(&before);
    click_with(&ctx, &mut canvas, middle(&before, "k"), 1.0, egui::Modifiers::NONE, &shown);
    frame_shown(&ctx, &mut canvas, 1.1, ctrl_down(false), &shown); // 104
    frame_shown(&ctx, &mut canvas, 1.2, ctrl_down(false), &shown); // 112
    let occupied = for_at(240, "    input out.k at 96\n    input out.m at 112\n");
    canvas.set_drawing(occupied, false);
    let (_, _, intents) = frame_shown(&ctx, &mut canvas, 2.5, vec![], &shown);
    // 112 is occupied by `m`, so nearest free place is 88 (24 above 112), not 112.
    assert_eq!(intents, vec![Intent::MoveTerminal { terminal: "input out.k".to_owned(), y: 88 }]);

    // 2. Structure shrinks so the target height (224) is past the new bottom edge (184): re-seated inside the new bounds.
    let tall = for_at(320, "    input out.k at 160\n    input out.m at 48\n");
    let (ctx, mut canvas) = canvas_of(&tall);
    click_with(&ctx, &mut canvas, middle(&tall, "k"), 1.0, egui::Modifiers::NONE, &shown);
    frame_shown(&ctx, &mut canvas, 1.2, ctrl_down(true), &shown); // 160 + 64 = 224
    let short = for_at(200, "    input out.k at 160\n    input out.m at 48\n");
    canvas.set_drawing(short, false);
    let (_, _, intents) = frame_shown(&ctx, &mut canvas, 2.5, vec![], &shown);
    assert_eq!(intents, vec![Intent::MoveTerminal { terminal: "input out.k".to_owned(), y: 184 }]);
}
