use x17_2_drop_order_and_raii::{clone_entry_name, describe_drop_order};

#[test]
fn reports_reverse_lifo_drop_order() {
    assert_eq!(
        describe_drop_order("file", "buffer"),
        "drop buffer, then file",
        "variables drop in reverse order of declaration (LIFO)"
    );
}

#[test]
fn clones_string_field_out_of_borrowed_tuple() {
    let entry = (String::from("worker"), 7);
    let tagged = clone_entry_name(&entry, "-ok");
    assert_eq!(
        tagged, "worker-ok",
        "expected cloned entry name with suffix appended"
    );
    assert_eq!(
        entry.0, "worker",
        "original tuple must still own its untouched String"
    );
}
