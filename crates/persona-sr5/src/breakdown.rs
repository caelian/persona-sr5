use super::*;

/// A number's popover: what it is worked out from and what could change it.
pub(super) struct Breakdown {
    title: String,
    total: String,
    /// How the value without bonuses comes about, and that value.
    base: Option<(String, i32)>,
    groups: Vec<BonusGroup>,
    /// Whether something changes the test that the total leaves out.
    marked: bool,
}

/// Around the number in its button.
const PADDING: Pixels = px(4.0);

/// What applies under one condition, or always: sources and what each adds.
#[derive(Debug, PartialEq)]
struct BonusGroup {
    condition: Option<String>,
    bonuses: Vec<(String, String)>,
}

impl Breakdown {
    pub(super) fn pool(rules: &Rules, title: String, pool: &DicePool) -> Self {
        Breakdown {
            title,
            total: pool.total().to_string(),
            base: Some((sum_text(&pool.base), pool.base())),
            groups: groups(rules, &pool.bonuses),
            marked: pool.bonuses.iter().any(|b| !b.in_total()),
        }
    }

    /// `total` is how the page writes the value.
    pub(super) fn value(rules: &Rules, title: String, total: String, value: &Value) -> Self {
        let base = base_text(&value.base);
        Breakdown {
            title,
            total,
            base: (!base.is_empty()).then(|| (base, value.base.value())),
            groups: groups(rules, &value.bonuses),
            marked: false,
        }
    }

    /// What a month of a lifestyle is made of.
    pub(super) fn lifestyle(rules: &Rules, title: String, cost: &LifestyleCost) -> Self {
        let line = |(part, by): &(CostPart, i64)| {
            let label = match part {
                CostPart::Lifestyle(id) => display_name(rules, "lifestyles", id),
                CostPart::Level(category) => tr!("{name} raised", name = category.name()),
                CostPart::Entertainment(pick) => entertainment_label(rules, pick),
                CostPart::Option(id) => display_name(rules, "lifestyle-options", id),
                CostPart::People => tr!("More people").into(),
                CostPart::Others => tr!("Paid by the others").into(),
                CostPart::Own(source) => source_label(rules, *source),
            };
            (label, signed_nuyen(*by))
        };
        Breakdown {
            title,
            total: nuyen(cost.month),
            base: None,
            groups: vec![BonusGroup {
                condition: None,
                bonuses: cost.parts.iter().map(line).collect(),
            }],
            marked: false,
        }
    }

    /// Bonuses to whatever test their condition describes.
    pub(super) fn situations(rules: &Rules, title: String, bonuses: &[Bonus]) -> Self {
        let groups = groups(rules, bonuses);
        Breakdown {
            title,
            total: counted(groups.len() as u16, tr!("situation"), tr!("situations")),
            base: None,
            groups,
            marked: false,
        }
    }

    /// The number as a button that opens the popover.
    pub(super) fn button(self, id: String, cx: &App) -> AnyElement {
        let number = div().text_sm().child(self.total.clone());
        self.opened_by(number, id, cx)
    }

    /// The same as a `figure`.
    pub(super) fn figure(self, id: String, cx: &App) -> AnyElement {
        let number = figure(self.total.clone(), cx);
        self.opened_by(number, id, cx)
    }

    fn opened_by(self, number: Div, id: String, cx: &App) -> AnyElement {
        // Beside the number, so that a column's numbers stay aligned.
        let mark = self.marked.then(|| {
            let mark = div().absolute().left(px(-4.0)).size(px(5.0));
            mark.rounded_full().bg(cx.theme().primary)
        });
        let button = Button::new(SharedString::from(id.clone()))
            .ghost()
            .xsmall()
            .h_auto()
            .px(PADDING)
            .child(number);
        let popover = Popover::new(SharedString::from(format!("{id}-breakdown")))
            .anchor(Anchor::TopRight)
            .trigger(button)
            .content(move |_, _, cx| self.content(cx));
        // In line with the plain numbers around it.
        div()
            .relative()
            .h_flex()
            .mx(-PADDING)
            .children(mark)
            .child(popover)
            .into_any_element()
    }

    fn content(&self, cx: &App) -> Div {
        let row = |label: Div, value: String| {
            div()
                .h_flex()
                .items_start()
                .justify_between()
                .gap_4()
                .child(label.flex_1().min_w_0())
                .child(div().flex_none().child(value))
        };
        let title = div().child(self.title.clone());
        let base = self.base.iter();
        let base = base.map(|(from, n)| row(muted(from.clone(), cx), n.to_string()));
        let groups = self.groups.iter().map(|group| {
            let condition = group.condition.iter();
            let bonuses = group.bonuses.iter();
            div()
                .v_flex()
                .gap_1()
                .children(condition.map(|c| div().pt_2().font_semibold().child(c.clone())))
                .children(bonuses.map(|(source, by)| row(muted(source.clone(), cx), by.clone())))
        });
        div()
            .v_flex()
            .w(px(340.0))
            .gap_1()
            .text_sm()
            // Not the weight of the cell the number is in.
            .font_normal()
            .child(row(title, self.total.clone()).font_semibold())
            .children(base)
            .children(groups)
    }
}

/// "Rating 5 + Intuition 6".
fn sum_text(parts: &[(BasePart, i32)]) -> String {
    let mut text = String::new();
    for (part, n) in parts {
        text += match n {
            _ if text.is_empty() => "",
            ..0 => " - ",
            _ => " + ",
        };
        text += &base_part(*part, n.abs());
    }
    text
}

/// "(2 × Strength 4 + Body 5 + Reaction 3) / 3, rounded up".
fn base_text(base: &Base) -> String {
    match base {
        Base::Sum(parts) => sum_text(parts),
        Base::Limit(parts) => tr!("(2 × {sum}) / 3, rounded up", sum = sum_text(parts)),
        Base::Monitor(part, limbs) => {
            let own = tr!("8 + {part} / 2, rounded up", part = sum_text(&[*part]));
            match limbs {
                0 => own,
                n => tr!("{own}, + Cyberlimbs {n}", own, n),
            }
        }
    }
}

fn base_part(part: BasePart, n: i32) -> String {
    match part {
        BasePart::Defaulting => tr!("{n} untrained", n),
        BasePart::Attribute(a) => format!("{} {n}", attribute_name(a)),
        BasePart::LimbAttribute(a, with) => format!("{} {n} ({})", attribute_name(a), with.name()),
        BasePart::OffHand => tr!("{n} off hand", n),
        BasePart::HeavyBow => tr!("{n} Strength below the bow's Rating", n),
        BasePart::Skillsoft => tr!("Skillsoft {n} (no Edge)", n),
        BasePart::Essence(exact) if exact != Essence::points(n as u8) => {
            tr!("Essence {n} (from {exact})", n, exact)
        }
        BasePart::Essence(_) => tr!("Essence {n}", n),
        BasePart::Autosoft(soft) => format!("{} {n}", soft.name()),
        BasePart::Matrix(a) => format!("{} {n}", matrix_attribute_name(a)),
        BasePart::DeviceRating => tr!("Device Rating {n}", n),
        BasePart::WornArmor => tr!("Worn armor {n}", n),
        BasePart::Rating => tr!("Rating {n}", n),
        BasePart::Armor => tr!("Armor {n}", n),
        BasePart::Accessories => tr!("Accessories {n}", n),
        BasePart::Pilot => tr!("Pilot {n}", n),
    }
}

/// By condition, what always applies first.
fn groups(rules: &Rules, bonuses: &[Bonus]) -> Vec<BonusGroup> {
    let mut groups: BTreeMap<Option<String>, Vec<(String, String)>> = BTreeMap::new();
    for bonus in bonuses {
        let condition = bonus_condition(rules, bonus);
        let text = (bonus_source(rules, bonus), by_text(bonus.kind, bonus.by));
        groups.entry(condition).or_default().push(text);
    }
    let groups = groups.into_iter().map(|(condition, mut bonuses)| {
        bonuses.sort();
        BonusGroup { condition, bonuses }
    });
    groups.collect()
}

/// "Semi-Automatics +2 dice", "+1 limit (Skillwires 3)": what a pool's total leaves out.
pub(super) fn left_out(rules: &Rules, bonuses: &[Bonus]) -> Vec<String> {
    let bonuses: Vec<_> = bonuses.iter().filter(|b| !b.in_total()).cloned().collect();
    let texts = groups(rules, &bonuses).into_iter().flat_map(|group| {
        let by = group.bonuses.iter();
        match group.condition {
            Some(condition) => {
                let by: Vec<_> = by.map(|(_, by)| by.as_str()).collect();
                vec![format!("{condition} {}", by.join(", "))]
            }
            None => by.map(|(from, by)| format!("{by} ({from})")).collect(),
        }
    });
    texts.collect()
}

/// "+2 dice".
pub(super) fn by_text(kind: BonusKind, by: i32) -> String {
    let unit = match (kind, by) {
        (BonusKind::InitiativeDice, _) => return tr!("{by}D6", by = format!("{by:+}")),
        (BonusKind::Value, _) => return format!("{by:+}"),
        (BonusKind::Boxes, 1 | -1) => tr!("box"),
        (BonusKind::Boxes, _) => tr!("boxes"),
        (BonusKind::Dice, 1 | -1) => tr!("die"),
        (BonusKind::Dice, _) => tr!("dice"),
        (BonusKind::Threshold, _) => tr!("threshold"),
        (BonusKind::Glitch, _) => tr!("to the 1s for a glitch"),
        (BonusKind::Limit, _) => tr!("limit"),
        (BonusKind::Damage, _) => tr!("DV"),
        (BonusKind::Opposed, 1 | -1) => tr!("die for the opponent"),
        (BonusKind::Opposed, _) => tr!("dice for the opponent"),
    };
    format!("{by:+} {unit}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use persona_sr5_core::character::Striking;

    #[test]
    fn numbers_are_explained() {
        let (rules, human) = rules_and_human();
        let picks = "[[quality]]\nid = \"quality/catlike\"\n[[gear]]\nid = \"vision/glasses\"\nrating = 3\n\
            [[gear.with]]\nid = \"vision/enhancement\"\nrating = 2\n";
        let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        assert_eq!(c.check(&rules), Vec::new());
        let text = |skill: &str| {
            let pool = c.dice_pool(&rules, skill, None).unwrap();
            (sum_text(&pool.base), groups(&rules, &pool.bonuses))
        };
        let group = |condition: Option<&str>, source: &str, by: &str| BonusGroup {
            condition: condition.map(str::to_owned),
            bonuses: vec![(source.to_owned(), by.to_owned())],
        };
        assert_eq!(
            text("skill/sneaking"),
            (
                "Agility 3 - 1 untrained".to_owned(),
                vec![group(None, "Catlike", "+2 dice")]
            )
        );
        let marked = |skill: &str| {
            let pool = c.dice_pool(&rules, skill, None).unwrap();
            Breakdown::pool(&rules, skill.into(), &pool).marked
        };
        assert_eq!(
            (marked("skill/sneaking"), marked("skill/perception")),
            (false, true)
        );
        let (_, seeing) = text("skill/perception");
        let source = "Vision enhancement 2 (Glasses)";
        let expected = BonusGroup {
            condition: Some("Noticing by sight".to_owned()),
            bonuses: ["+2 dice", "+2 limit"]
                .map(|by| (source.to_owned(), by.to_owned()))
                .to_vec(),
        };
        assert_eq!(seeing, [expected]);
        assert_eq!(
            base_text(&c.limit(&rules, Limit::Social).base),
            "(2 × Charisma 3 + Willpower 3 + Essence 6) / 3, rounded up"
        );
        let part = BasePart::Essence(c.essence(&rules));
        assert_eq!(base_part(part, 6), "Essence 6");
        assert_eq!(base_part(part, 7), "Essence 7 (from 6)");
    }

    #[test]
    fn bonuses_for_some_tests_are_named() {
        let (rules, human) = rules_and_human();
        let picks = "[[quality]]\nid = \"quality/codeslinger\"\nmatrix-action = \"matrix-action/brute-force\"\n\
            [[quality]]\nid = \"quality/toughness\"\n\
            [[skill]]\nid = \"skill/cybercombat\"\nrating = 1\n";
        let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        let pool = c.dice_pool(&rules, "skill/cybercombat", None).unwrap();
        let of = Breakdown::pool(&rules, "Cybercombat".into(), &pool);
        assert_eq!((&*of.total, of.marked), ("4", true));
        let action = BonusGroup {
            condition: Some("Brute Force".into()),
            bonuses: vec![("Codeslinger".into(), "+2 dice".into())],
        };
        assert_eq!(of.groups, [action]);

        // A soft beats the skill, but not what it is specialized in.
        let picks = "[[gear]]\nid = \"cyber/skilljack\"\nrating = 3\n\
            [[gear]]\nid = \"cyber/skillwires\"\nrating = 3\noffline = true\n\
            [[gear]]\nid = \"software/activesoft\"\nrating = 3\nskill = \"skill/pistols\"\n\
            [[skill]]\nid = \"skill/pistols\"\nrating = 2\nspecializations = [\"semi-automatics\"]\n";
        let mut chipped = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
        chipped.attributes = NATURAL.map(|a| (a, 3)).into();
        let specialized = |c: &Character| {
            let pool = c.dice_pool(&rules, "skill/pistols", None).unwrap();
            let group = groups(&rules, &pool.bonuses).remove(0);
            (pool.total(), group.condition.unwrap(), group.bonuses)
        };
        let dice = |by: &str| vec![("Pistols".to_owned(), by.to_owned())];
        let instead = "Semi-Automatics, learned instead (Edge)".to_owned();
        assert_eq!(specialized(&chipped), (6, instead, dice("+1 die")));
        chipped.gear.clear();
        let expected = (5, "Semi-Automatics".to_owned(), dice("+2 dice"));
        assert_eq!(specialized(&chipped), expected);

        let arm = Striking::Limb(LimbPlace::Arm, Some(Side::Left));
        let off_hand = [
            (BasePart::Rating, 3),
            (BasePart::LimbAttribute(Attribute::Agility, arm), 5),
            (BasePart::OffHand, -2),
        ];
        assert_eq!(
            sum_text(&off_hand),
            "Rating 3 + Agility 5 (left arm) - 2 off hand"
        );

        let monitor = c.monitor(&rules, Attribute::Body);
        assert_eq!(base_text(&monitor.base), "8 + Body 3 / 2, rounded up");
        let in_german = Language::German.during(|| {
            let by = by_text(BonusKind::InitiativeDice, 1);
            [sum_text(&off_hand), base_text(&monitor.base), by]
        });
        assert_eq!(
            in_german,
            [
                "Stufe 3 + Geschicklichkeit 5 (Arm links) - 2 Nebenhand",
                "8 + Konstitution 3 / 2, aufgerundet",
                "+1W6",
            ]
        );
        assert_eq!(monitor.total(), 10);
    }
}
