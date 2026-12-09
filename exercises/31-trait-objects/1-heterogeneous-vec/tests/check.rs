use x31_1_heterogeneous_vec::{Bullet, Heading, Printable, make_item, render_all};

#[test]
fn formats_heading_and_bullet_items() {
    let h = Heading {
        text: String::from("Agenda"),
    };
    let b = Bullet {
        text: String::from("Review traits"),
    };
    assert_eq!(h.format_line(), "# Agenda");
    assert_eq!(b.format_line(), "- Review traits");
}

#[test]
fn make_item_and_render_all_mix_types_in_one_vec() {
    let doc: Vec<Box<dyn Printable>> = vec![
        make_item(true, "Plan"),
        make_item(false, "Write tests"),
        make_item(false, "Run verify"),
    ];
    assert_eq!(
        render_all(&doc),
        vec![
            String::from("# Plan"),
            String::from("- Write tests"),
            String::from("- Run verify"),
        ],
        "render_all should call format_line dynamically on each boxed item"
    );
    assert_eq!(render_all(&[]), Vec::<String>::new());
}
