use super::*;

#[test]
fn a_moved_box_is_ticked_where_it_shows() {
    let mut c = Canvas::new(false);
    c.add_page((200.0, 100.0));
    // Turned by a quarter around a point, then twice as large.
    let far = c.place([1.0, 0.0, 0.0, 1.0, 50.0, 20.0]);
    let turned = c.place([0.0, 2.0, -2.0, 0.0, 0.0, 0.0]);
    let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (0.0, 5.0)];
    c.tick("a", corners, (rgb(0), rgb(0)), c.mark());
    c.unplace(turned);
    c.unplace(far);
    let shown = [(50.0, 20.0), (50.0, 40.0), (40.0, 40.0), (40.0, 20.0)];
    assert_eq!(c.pages[0].ticks[0].corners, shown);
    assert_eq!(c.matrix, STILL);
}

#[test]
fn nothing_is_put_within_a_command() {
    let mut c = Canvas::new(false);
    c.add_page((200.0, 100.0));
    let line = |c: &mut Canvas| {
        let paint = Paint {
            fill: Some(rgb(0)),
            stroke: None,
            dash: None,
        };
        c.shape(&[Step::To((1.0, 1.0)), Step::To((9.0, 9.0))], paint, false);
    };
    let first = c.mark();
    line(&mut c);
    for mark in [first, first + 3, c.mark(), 0] {
        let all = c.pages[0].content.clone();
        let above = c.lift(mark);
        assert!(c.pages[0].content.ends_with(b"\n"), "{mark}");
        c.lower(above);
        assert_eq!(c.pages[0].content, all, "{mark}");
    }
    assert!(c.lift(c.mark()).is_empty());
    let above = c.lift(first);
    assert!(above.starts_with(b"q\n"));
}
