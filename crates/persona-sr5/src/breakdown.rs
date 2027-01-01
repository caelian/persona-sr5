use super::*;

/// A number's popover: what it is worked out from and what could change it.
pub(super) struct Breakdown {
    title: String,
    total: String,
    /// How the value without bonuses comes about, and that value.
    base: Option<(String, i32)>,
    groups: Vec<BonusGroup>,
    /// What the dice add up to where that is less than none.
    below_zero: Option<i32>,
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
        Self::pool_beside(rules, title, pool, &[])
    }

    /// The same without a mark for what the values beside it have, see `Bonus::is_counted`.
    pub(super) fn pool_beside(
        rules: &Rules,
        title: String,
        pool: &DicePool,
        counted: &[BonusKind],
    ) -> Self {
        Breakdown {
            title,
            total: pool.total().to_string(),
            base: Some((sum_text(&pool.base), pool.base())),
            groups: groups(rules, &pool.bonuses),
            below_zero: pool.below_zero(),
            marked: pool.bonuses.iter().any(|b| !b.is_counted(counted)),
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
            below_zero: None,
            marked: false,
        }
    }

    /// What a month of a lifestyle is made of.
    pub(super) fn lifestyle(rules: &Rules, title: String, cost: &LifestyleCost) -> Self {
        let line = |(part, by): &(CostPart, i64)| {
            let label = match part {
                CostPart::Lifestyle(id) => display_name(rules, Category::Lifestyles, id),
                CostPart::Level(category) => tr!("{name} raised", name = category.name()),
                CostPart::Entertainment(pick) => entertainment_label(rules, pick),
                CostPart::Option(id) => display_name(rules, Category::LifestyleOptions, id),
                CostPart::People => tr!("More people").into(),
                CostPart::Others => tr!("Paid by the others").into(),
                CostPart::Own(source) | CostPart::TrustFund(source) => source_label(rules, *source),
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
            below_zero: None,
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
            below_zero: None,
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
            .children(
                self.below_zero
                    .map(|n| div().pt_2().child(below_zero_text(n))),
            )
    }
}

pub(super) fn below_zero_text(sum: i32) -> String {
    tr!("Adds up to {sum}: more dice make up for that first", sum)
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

/// "Semi-Automatics +2 dice", "+1 limit (Skillwires 3)": what a pool's total and the
/// values beside it leave out, see `Bonus::is_counted`.
pub(super) fn left_out(rules: &Rules, bonuses: &[Bonus], counted: &[BonusKind]) -> Vec<String> {
    let bonuses = bonuses.iter().filter(|b| !b.is_counted(counted));
    let bonuses: Vec<_> = bonuses.cloned().collect();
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

#[cfg(test)]
mod tests;
