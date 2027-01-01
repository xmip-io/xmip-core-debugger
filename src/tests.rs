use std::assert_matches;
use std::collections::BTreeMap;

use codec::form::Form;
use configure::fixture::test_cluster;
use expression::{Name, Names};

use super::*;

/// The test cluster's scope.
fn cluster() -> String {
    test_cluster().scope()
}

/// The scope of its first node.
fn node() -> String {
    test_cluster().node_scope(0)
}

struct Promoted(BTreeMap<&'static str, &'static str>);

impl Names for Promoted {
    fn value(&self, name: &Name) -> Option<&str> {
        self.0.get(name.text()).copied()
    }
}

fn on(scope: &str) -> Breakpoint {
    Breakpoint {
        id: 7,
        scope: of_subscription(scope, "Orders"),
        by: "CN=alice".to_string(),
        ..Breakpoint::default()
    }
}

fn active(breakpoints: Vec<Breakpoint>) -> Standing {
    Standing {
        activation: Activation {
            active: true,
            ..Activation::default()
        },
        breakpoints,
        paused: Vec::new(),
    }
}

fn at(subscription: &str) -> Reach<'_> {
    Reach {
        subscription,
        journey: 1,
        from: [Some(2), Some(3)],
    }
}

#[test]
fn a_breakpoint_stands_on_a_subscription_of_the_cluster_or_of_one_node() {
    for scope in [cluster(), node()] {
        let watch = Watch::of(&node(), active(vec![on(&scope)]));
        let none = Promoted(BTreeMap::new());
        assert_eq!(watch.reached(at("Orders"), &none), [7]);
        assert_eq!(watch.reached(at("Invoices"), &none), [0; 0]);
        assert!(watch.stands_on("Orders") && !watch.stands_on("Invoices"));
    }
    let elsewhere = Watch::of(&test_cluster().node_scope(1), active(vec![on(&node())]));
    assert!(!elsewhere.stands_on("Orders"));
}

#[test]
fn nothing_is_reached_while_the_debugger_is_not_active() {
    let mut standing = active(vec![on(&cluster())]);
    standing.activation.active = false;
    assert!(Watch::of(&node(), standing).is_empty());
}

#[test]
fn a_breakpoint_s_expression_and_journey_say_which_reach_it() {
    let read = |text: &str| Breakpoint {
        expression: Some(text.to_string()),
        ..on(&cluster())
    };
    let names = Promoted(BTreeMap::from([("message.Customer", "example")]));
    let reached =
        |one: Breakpoint| Watch::of(&node(), active(vec![one])).reached(at("Orders"), &names);
    assert_eq!(reached(read("message.Customer == \"example\"")), [7]);
    assert_eq!(reached(read("message.Customer == \"other\"")), [0; 0]);
    assert_eq!(reached(read("message.Region == \"north\"")), [0; 0]);
    for (journey, met) in [(1, 1), (2, 1), (3, 1), (4, 0)] {
        let one = Breakpoint {
            journey: Some(journey),
            ..on(&cluster())
        };
        assert_eq!(reached(one).len(), met, "{journey}");
    }
}

#[test]
fn one_journey_pauses_at_a_time_from_the_hit_it_counts_to() {
    let mut one = on(&cluster());
    assert!(one.pauses(1, false) && !one.pauses(2, true));
    one.from_hit = 3;
    assert!(!one.pauses(2, false) && one.pauses(3, false) && one.pauses(4, false));
    one.all = true;
    assert!(one.pauses(4, true) && !one.pauses(2, true));
}

#[test]
fn a_scope_that_is_no_subscription_s_and_a_condition_that_does_not_parse_are_refused() {
    let (cluster, node) = (cluster(), node());
    for scope in [
        String::new(),
        "Orders".to_string(),
        "xmip:///".to_string(),
        cluster.clone(),
        format!("{cluster}/subscription"),
        format!("{cluster}/subscription/"),
        format!("{cluster}/SendPort/Orders"),
        node.clone(),
        format!("{node}/subscription/ "),
        format!("{node}/other/subscription/Orders"),
        "xmip:////subscription/Orders".to_string(),
    ] {
        let one = Breakpoint {
            scope: scope.clone(),
            ..on(&cluster)
        };
        assert_matches!(one.checked(), Err(_), "{scope}");
        assert_eq!(subscription(&scope), None, "{scope}");
    }
    let named = format!("{cluster}/subscription/a/b");
    assert_eq!(subscription(&named), Some((cluster.as_str(), "a/b")));
    for expression in ["message.Customer ==".to_string(), "x".repeat(LONGEST + 1)] {
        let one = Breakpoint {
            expression: Some(expression),
            ..on(&cluster)
        };
        assert_matches!(one.checked(), Err(_));
    }
}

#[test]
fn a_journey_goes_on_once_resumed_or_once_the_debugger_is_deactivated_after_it() {
    let mut paused = XmipPausedJourney {
        place: 5,
        ..XmipPausedJourney::default()
    };
    let mut activation = Activation {
        resumed_through: 4,
        ..Activation::default()
    };
    assert!(!paused.goes_on(&activation));
    activation.resumed_through = 5;
    assert!(paused.goes_on(&activation));
    activation.resumed_through = 0;
    paused.resumed_by = Some("CN=alice".to_string());
    assert!(paused.goes_on(&activation));
}

#[test]
fn every_record_change_and_read_crosses_its_bytes_as_it_was_and_no_unknown_kind_is_read() {
    let breakpoint = Breakpoint {
        expression: Some("true".to_string()),
        journey: Some(9),
        all: true,
        from_hit: 2,
        ..on(&node())
    };
    let paused = XmipPausedJourney {
        journey: 1,
        breakpoint: 7,
        kept: vec![1, 2],
        resumed_by: Some("CN=bo".to_string()),
        ..XmipPausedJourney::default()
    };
    let by = "CN=alice".to_string();
    let changes = [
        Change::Activate { by: by.clone() },
        Change::Deactivate { by: by.clone() },
        Change::Set(breakpoint.clone()),
        Change::Remove { breakpoint: 7 },
        Change::Pause(paused.clone()),
        Change::Resume { journey: 1, by },
        Change::Release { journey: 1 },
    ];
    for change in changes {
        assert_eq!(Change::from_bytes(&change.bytes()).expect("read"), change);
    }
    let standing = Standing {
        paused: vec![paused],
        ..active(vec![breakpoint])
    };
    assert_eq!(
        Standing::from_bytes(&standing.bytes()).expect("read"),
        standing
    );
    for which in [Which::Paused, Which::Resumed, Which::One(4)] {
        let read = Read {
            which,
            after: 3,
            most: 10,
        };
        assert_eq!(Read::from_bytes(&read.bytes()).expect("read"), read);
    }
    assert_matches!(Change::from_bytes(&[9]), Err(_));
    assert_matches!(Read::from_bytes(&[9; 29]), Err(_));
}
