use x46_1_todo_store_ops::{ListError, TodoList};

#[test]
fn supports_add_complete_remove_and_monotonic_ids() {
    let mut list = TodoList::new();
    assert_eq!(list.add("   "), Err(ListError::EmptyTitle));

    let id1 = list.add("  Buy milk ").expect("add 1");
    let id2 = list.add("Write tests").expect("add 2");
    assert_eq!((id1, id2), (1, 2));
    assert_eq!(list.pending_count(), 2);

    list.complete(id1).expect("complete 1");
    assert_eq!(list.pending_count(), 1);
    assert_eq!(list.complete(id1), Err(ListError::AlreadyDone(id1)));
    assert_eq!(list.complete(99), Err(ListError::NotFound(99)));

    let removed = list.remove(id2).expect("remove 2");
    assert_eq!(removed.title, "Write tests");
    assert_eq!(list.remove(id2), Err(ListError::NotFound(id2)));

    let id3 = list.add("Deploy").expect("add 3");
    assert_eq!(id3, 3, "IDs must stay monotonic even after removal");
    assert_eq!(list.pending_count(), 1);
}
