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
                CostPart::Level(category) => format!("{} raised", category.name()),
                CostPart::Entertainment(pick) => entertainment_label(rules, pick),
                CostPart::Option(id) => display_name(rules, "lifestyle-options", id),
                CostPart::People => "More people".into(),
                CostPart::Others => "Paid by the others".into(),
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
            total: counted(groups.len() as u16, "situation"),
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
        Base::Limit(parts) => format!("(2 × {}) / 3, rounded up", sum_text(parts)),
        Base::Monitor(part, limbs) => {
            let own = format!("8 + {} / 2, rounded up", sum_text(&[*part]));
            match limbs {
                0 => own,
                n => format!("{own}, + Cyberlimbs {n}"),
            }
        }
    }
}

fn base_part(part: BasePart, n: i32) -> String {
    match part {
        BasePart::Defaulting => format!("{n} untrained"),
        BasePart::Attribute(a) => format!("{a:?} {n}"),
        BasePart::LimbAttribute(a, with) => format!("{a:?} {n} ({})", with.name()),
        BasePart::OffHand => format!("{n} off hand"),
        BasePart::HeavyBow => format!("{n} Strength below the bow's Rating"),
        BasePart::Skillsoft => format!("Skillsoft {n} (no Edge)"),
        BasePart::Essence(exact) if exact != Essence::points(n as u8) => {
            format!("Essence {n} (from {exact})")
        }
        BasePart::Essence(_) => format!("Essence {n}"),
        BasePart::Autosoft(soft) => format!("{} {n}", soft.name()),
        BasePart::Matrix(a) => format!("{} {n}", matrix_attribute_name(a)),
        BasePart::DeviceRating => format!("Device Rating {n}"),
        BasePart::WornArmor => format!("Worn armor {n}"),
        part => format!("{part:?} {n}"),
    }
}

/// By condition, what always applies first.
fn groups(rules: &Rules, bonuses: &[Bonus]) -> Vec<BonusGroup> {
    let mut groups: BTreeMap<Option<String>, Vec<(String, String)>> = BTreeMap::new();
    for bonus in bonuses {
        let condition = condition(rules, bonus);
        let label = match (bonus.scope, bonus.source) {
            (
                Scope::Specialization {
                    name,
                    covers: Specialized::Always,
                },
                Source::Granted { id, .. },
            ) => specialization_name(rules, id, name),
            _ => source_label(rules, bonus.source),
        };
        let text = (label, by_text(bonus.kind, bonus.by));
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

/// When the bonus counts; `None` = always. A condition names its tests itself.
fn condition(rules: &Rules, bonus: &Bonus) -> Option<String> {
    let spirits = |id: &str| display_name(rules, "spirits", id);
    let scope = match bonus.scope {
        Scope::All => None,
        Scope::Action(id) => Some(display_name(rules, "matrix-actions", id)),
        Scope::Spirit(id) => Some(spirits(id)),
        Scope::OtherSpirits(not) => {
            let not: Vec<_> = not.iter().map(|id| spirits(id)).collect();
            Some(format!("All but {}", not.join(", ")))
        }
        Scope::Spell(category) => Some(format!("{category:?} spells")),
        Scope::Specialization {
            covers: Specialized::Always,
            ..
        } => None,
        Scope::Specialization { name, covers } => {
            let skill = match bonus.source {
                Source::Granted { id, .. } => id,
                _ => "",
            };
            let name = specialization_name(rules, skill, name);
            Some(match covers {
                Specialized::LearnedInstead => format!("{name}, learned instead (Edge)"),
                _ => name,
            })
        }
    };
    let when = bonus.when.map(|c| display_name(rules, "conditions", c));
    when.or(scope)
}

/// "Vision enhancement 2 (Glasses)".
pub(super) fn source_label(rules: &Rules, source: Source) -> String {
    let rated = |name: String, rating: Option<u8>| match rating {
        Some(n) => format!("{name} {n}"),
        None => name,
    };
    match source {
        Source::Granted { category, id, .. } => display_name(rules, category, id),
        Source::Quality(pick) => {
            let label = rated(display_name(rules, "qualities", &pick.id), pick.rating);
            let label = with_choice(label, pick.hand.map_or("", Side::name));
            // One can have several addictions.
            match pick
                .detail
                .as_deref()
                .filter(|_| pick.depends(rules).is_some())
            {
                Some(of) => with_choice(label, &habit_name(rules, of)),
                None => label,
            }
        }
        Source::Mentor(pick) => {
            let mentor = pick.mentor.as_deref().unwrap_or_default();
            display_name(rules, "mentor-spirits", mentor)
        }
        Source::Power(power) => {
            let label = rated(power_label(rules, power.pick), power.level);
            match power.focus {
                Some(focus) => format!("{label} ({})", display_name(rules, "gear", &focus.id)),
                None => label,
            }
        }
        Source::Gear { pick, host, .. } => {
            let label = rated(gear_label(rules, pick), pick.rating);
            match host {
                Some(host) => format!("{label} ({})", gear_label(rules, host)),
                None => label,
            }
        }
    }
}

/// "+2 dice".
pub(super) fn by_text(kind: BonusKind, by: i32) -> String {
    let unit = match (kind, by) {
        (BonusKind::InitiativeDice, _) => return format!("{by:+}D6"),
        (BonusKind::Value, _) => return format!("{by:+}"),
        (BonusKind::Boxes, 1 | -1) => "box",
        (BonusKind::Boxes, _) => "boxes",
        (BonusKind::Dice, 1 | -1) => "die",
        (BonusKind::Dice, _) => "dice",
        (BonusKind::Threshold, _) => "threshold",
        (BonusKind::Glitch, _) => "to the 1s for a glitch",
        (BonusKind::Limit, _) => "limit",
        (BonusKind::Damage, _) => "DV",
        (BonusKind::Opposed, 1 | -1) => "die for the opponent",
        (BonusKind::Opposed, _) => "dice for the opponent",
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
        assert_eq!(c.check(&rules), Vec::<String>::new());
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
        assert_eq!(monitor.total(), 10);
    }
}
