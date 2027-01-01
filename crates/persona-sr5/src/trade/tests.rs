use super::*;
use persona_sr5_core::character::LifestylePick;
use persona_sr5_core::edit::gear::{buy, new_pick};

#[test]
fn the_percentage_steps_to_the_next_amount() {
    let deal = |buys, list| Deal {
        buys,
        list,
        start: None,
        sells: !buys,
        back: None,
        leaves_hole: false,
    };
    let buy = deal(true, 725);
    assert_eq!(buy.step(725, true), Some(906));
    assert_eq!(buy.step(906, false), Some(725));
    assert_eq!(buy.step(800, false), Some(725));
    assert_eq!(buy.step(2900, true), None);
    assert_eq!(percent(906, 725), 125);
    let sale = deal(false, 1000);
    assert_eq!(sale.step(250, true), Some(300));
    assert_eq!(sale.step(0, false), None);
    // Of cheap goods several steps are the same amount.
    assert_eq!(deal(false, 5).step(1, true), Some(2));
}

#[test]
fn goods_are_asked_about_where_nuyen_change_hands() {
    let (rules, mut c) = rules_and_human();
    let pistol = rules.gear.iter().find(|g| g.id == "weapon/ares-predator-v");
    let pistol = new_pick(pistol.unwrap());
    let list = pistol.cost(&rules);
    let buy = |r: &Rules, c: &mut Character| buy(r, c, &vec![], pistol.clone());
    let remove = |_: &Rules, c: &mut Character| c.gear.clear();
    assert_eq!(Deal::of(&rules, &c, &buy), None);
    c.career = Some(Career::new(c.clone()));
    let bought = Deal::of(&rules, &c, &buy).unwrap();
    assert_eq!(
        (bought.buys, bought.start, bought.back),
        (true, Some(list), None)
    );
    c.change_in_play(&rules, InPlay::Paid(900), |c| buy(&rules, c));
    let gone = Deal::of(&rules, &c, &remove).unwrap();
    assert_eq!(
        (gone.buys, gone.sells, gone.back.as_deref()),
        (false, true, Some("+900¥"))
    );
    assert_eq!(gone.start, Some(share(list, 25)));
    let wear = |_: &Rules, c: &mut Character| c.gear[0].stowed = true;
    assert_eq!(Deal::of(&rules, &c, &wear), None);

    // Months are paid by the list; there is only something to ask when one is gone.
    let month = |n| {
        move |_: &Rules, c: &mut Character| {
            c.lifestyles = vec![LifestylePick::new("lifestyle/low".into())];
            c.lifestyles[0].months = n;
        }
    };
    assert_eq!(Deal::of(&rules, &c, &month(1)), None);
    c.change_in_play(&rules, InPlay::Edited, |c| month(1)(&rules, c));
    c.change_in_play(&rules, InPlay::Edited, |c| month(2)(&rules, c));
    let lived = Deal::of(&rules, &c, &month(1)).unwrap();
    assert_eq!(
        (lived.sells, lived.back.as_deref()),
        (false, Some("+2,000¥"))
    );
}
