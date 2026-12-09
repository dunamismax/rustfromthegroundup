use x30_2_trait_bounds_and_where::{Describable, banner, inspect, pair_report};

#[derive(Debug)]
struct Tool {
    name: String,
}

impl Describable for Tool {
    fn describe(&self) -> String {
        format!("tool:{}", self.name)
    }
}

#[derive(Debug)]
struct Task {
    id: u32,
}

impl Describable for Task {
    fn describe(&self) -> String {
        format!("task#{}", self.id)
    }
}

#[test]
fn banner_works_for_any_describable_type() {
    let tool = Tool {
        name: String::from("hammer"),
    };
    let task = Task { id: 7 };
    assert_eq!(banner(&tool), "*** tool:hammer ***");
    assert_eq!(banner(&task), "*** task#7 ***");
}

#[test]
fn pair_report_joins_two_values_of_the_same_type() {
    let a = Tool {
        name: String::from("saw"),
    };
    let b = Tool {
        name: String::from("wrench"),
    };
    assert_eq!(pair_report(&a, &b), "tool:saw + tool:wrench");
}

#[test]
fn inspect_formats_debug_and_description() {
    let task = Task { id: 42 };
    assert_eq!(inspect(&task), "Task { id: 42 } -> task#42");
}
