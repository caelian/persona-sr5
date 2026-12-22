use super::*;

const CATEGORIES: [SkillCategory; 7] = [
    SkillCategory::Combat,
    SkillCategory::Physical,
    SkillCategory::Social,
    SkillCategory::Magical,
    SkillCategory::Resonance,
    SkillCategory::Technical,
    SkillCategory::Vehicle,
];

pub(super) fn skills(
    rules: &Rules,
    character: &Character,
    knowledge_names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let with_points = !matches!(character.creation, Creation::PointBuy { .. });
    let max = rules.creation.active_skill_max;
    let mut page = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Skill groups"));
    for group in &rules.skill_groups {
        let id = group.id.clone();
        let members: Vec<&Skill> = rules.members(&id).collect();
        let ratings = members
            .iter()
            .map(|m| character.skill_rating(rules, &m.id, None));
        let (low, high) = (
            ratings.clone().min().unwrap_or(0),
            ratings.max().unwrap_or(0),
        );
        let rating = if with_points {
            character.group_rating(rules, &id)
        } else {
            low
        };
        // A rated group stays visible so it can be lowered; creation_report flags it.
        if rating == 0
            && !(character.group_available(rules, &id)
                && allowed(rules, character, "skill-groups", &id)
                && members.iter().all(|m| {
                    character.skill_available(rules, m)
                        && allowed(rules, character, "skills", &m.id)
                }))
        {
            continue;
        }
        let free = character.free_group_rating(rules, &id);
        let label = name_cell(display_name(rules, "skill-groups", &id), free, cx);
        let editor = if with_points {
            stepper(
                format!("group-{id}"),
                rating,
                free..=max,
                cx,
                move |c, rating| {
                    let bought = if rating > free { rating } else { 0 };
                    set_or_remove(&mut c.skill_groups, id.clone(), bought)
                },
            )
            .into_any_element()
        } else {
            // Point-buy has no group ratings: shift every member skill by one.
            let members: Vec<String> = members.iter().map(|s| s.id.clone()).collect();
            stepper(
                format!("group-{id}"),
                low,
                0..=max.saturating_sub(high - low),
                cx,
                move |c, to| {
                    for member in &members {
                        edit_skill(c, member, None, 0, |p| p.rating = p.rating + to - low);
                    }
                },
            )
            .into_any_element()
        };
        page = page.child(div().h_flex().child(label).child(editor));
    }
    page = page.child(knowledge(rules, character, knowledge_names, cx));
    let mut header = div()
        .h_flex()
        .pt_4()
        .font_semibold()
        .child(cell(200.0).child("Skill"))
        .child(cell(120.0).child("Rating"));
    if with_points {
        header = header.child(cell(120.0).child("Points"));
    }
    header = header.child(cell(200.0).child("Specialization"));
    if with_points {
        header = header.child(cell(120.0).child("Spec. points"));
    }
    page = page.child(header);
    for category in CATEGORIES {
        let shown: Vec<&Skill> = rules
            .skills
            .iter()
            .filter(|s| s.category == category)
            .filter(|s| {
                (character.skill_available(rules, s) && allowed(rules, character, "skills", &s.id))
                    || character.skills.iter().any(|p| p.id == s.id)
            })
            .collect();
        if shown.is_empty() {
            continue;
        }
        page = page.child(div().pt_2().font_semibold().child(format!("{category:?}")));
        for skill in shown {
            let id = &skill.id;
            if !skill.specific {
                page = page.child(skill_row(rules, character, skill, None, with_points, cx));
            }
            for pick in character
                .skills
                .iter()
                .filter(|p| &p.id == id && p.detail.is_some())
            {
                page = page.child(skill_row(
                    rules,
                    character,
                    skill,
                    pick.detail.clone(),
                    with_points,
                    cx,
                ));
            }
            if skill.specific {
                let id = id.clone();
                let title =
                    SharedString::from(format!("Add {}", display_name(rules, "skills", &id)));
                page = page.child(
                    div()
                        .h_flex()
                        .child(cell(200.0).child(display_name(rules, "skills", &id)))
                        .child(
                            Button::new(SharedString::from(format!("{id}-add")))
                                .label("Add...")
                                .small()
                                .compact()
                                .on_click(cx.listener(move |_, _, window, cx| {
                                    let id = id.clone();
                                    ask_text(title.clone(), window, cx, move |c, detail| {
                                        // An existing detail is reused, never listed twice.
                                        edit_skill(c, &id, Some(&detail), 0, |p| {
                                            p.rating = p.rating.max(1)
                                        })
                                    });
                                })),
                        ),
                );
            }
        }
    }
    page
}

/// One active-skill row; `detail` picks the exotic "(specific)" pick.
fn skill_row(
    rules: &Rules,
    character: &Character,
    skill: &Skill,
    detail: Option<String>,
    with_points: bool,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let id = &skill.id;
    let max = character.skill_max(rules, SkillKey::Active(id, detail.as_deref()));
    let text = rules.text("en", "skills", id);
    let spec_name = |s: &String| {
        text.and_then(|t| t.specializations.get(s))
            .unwrap_or(s)
            .clone()
    };
    let free = character.free_skill_rating(rules, id);
    let group = skill
        .group
        .as_ref()
        .map_or(0, |g| character.group_rating(rules, g));
    let floor = group.max(free);
    // Core p.88: no skill or specialization points on a member of a rated group;
    // points already there stay lowerable and creation_report names them.
    let points_max = |max: u8| if group > 0 { 0 } else { max };
    let pick = character
        .skills
        .iter()
        .find(|p| &p.id == id && p.detail == detail);
    let rating = pick.map_or(floor, |p| p.rating);
    let specs = pick.map_or(0, |p| {
        p.specializations.len() + p.custom_specializations.len()
    }) as u8;
    let set = |f: fn(&mut SkillPick, u8)| {
        let (id, detail) = (id.clone(), detail.clone());
        move |c: &mut Character, value: u8| {
            edit_skill(c, &id, detail.as_deref(), floor, |p| f(p, value))
        }
    };
    let name = display_name(rules, "skills", id);
    let key = format!("{id}-{}", detail.as_deref().unwrap_or_default());
    let mut row = div()
        .h_flex()
        .child(name_cell(
            match &detail {
                Some(d) => format!("{name} ({d})"),
                None => name,
            },
            free,
            cx,
        ))
        .child(cell(120.0).child(stepper(
            format!("{key}-rating"),
            rating,
            floor..=max,
            cx,
            set(|p, v| p.rating = v),
        )));
    if with_points {
        row = row.child(cell(120.0).child(stepper(
            format!("{key}-points"),
            pick.map_or(0, |p| p.points),
            0..=points_max(rating.saturating_sub(floor)),
            cx,
            set(|p, v| p.points = v),
        )));
    }
    let mut spec = cell(200.0);
    if rating > 0 {
        let label = pick
            .and_then(|p| {
                p.specializations
                    .first()
                    .map(spec_name)
                    .or_else(|| p.custom_specializations.first().cloned())
            })
            .unwrap_or("None".to_string());
        // At creation a skill takes one specialization, so every choice replaces it.
        let choose = |listed: Option<String>| -> MenuAction {
            let (id, detail) = (id.clone(), detail.clone());
            Rc::new(
                move |this: &mut Persona, _: &mut Window, cx: &mut Context<Persona>| {
                    let listed = listed.clone();
                    this.edit(cx, |c| {
                        edit_skill(c, &id, detail.as_deref(), floor, |p| {
                            p.specializations = listed.into_iter().collect();
                            p.custom_specializations.clear();
                        })
                    })
                },
            )
        };
        let custom: MenuAction = {
            let (id, detail) = (id.clone(), detail.clone());
            Rc::new(
                move |_: &mut Persona, window: &mut Window, cx: &mut Context<Persona>| {
                    let (id, detail) = (id.clone(), detail.clone());
                    ask_text("Specialization", window, cx, move |c, spec| {
                        edit_skill(c, &id, detail.as_deref(), floor, |p| {
                            p.specializations.clear();
                            p.custom_specializations = vec![spec];
                        })
                    });
                },
            )
        };
        let items = std::iter::once(("None".to_string(), choose(None)))
            .chain(
                skill
                    .specializations
                    .iter()
                    .map(|s| (spec_name(s), choose(Some(s.clone())))),
            )
            .chain(std::iter::once(("Custom...".to_string(), custom)))
            .collect();
        spec = spec.child(menu(format!("{key}-spec"), label, items, cx));
    }
    row = row.child(spec);
    if with_points {
        row = row.child(cell(120.0).child(stepper(
            format!("{key}-spec-points"),
            pick.map_or(0, |p| p.specialization_points),
            0..=points_max(specs),
            cx,
            set(|p, v| p.specialization_points = v),
        )));
    }
    row
}

/// A skill's name, with the exotic skill's detail.
pub(super) fn skill_label(rules: &Rules, id: &str, detail: &Option<String>) -> String {
    let name = display_name(rules, "skills", id);
    match detail {
        Some(d) => format!("{name} ({d})"),
        None => name,
    }
}

/// The skills in the allowed books that `fits` accepts, as id and detail.
/// Ruling (user): an exotic skill is chosen from the character's picks of it, so
/// its detail matches exactly.
pub(super) fn skill_options(
    rules: &Rules,
    character: &Character,
    fits: impl Fn(&Skill) -> bool,
) -> Vec<(String, Option<String>)> {
    rules
        .skills
        .iter()
        .filter(|s| fits(s) && allowed(rules, character, "skills", &s.id))
        .flat_map(|s| {
            let details: Vec<_> = if s.specific {
                character
                    .skills
                    .iter()
                    .filter(|p| p.id == s.id && p.detail.is_some())
                    .map(|p| p.detail.clone())
                    .collect()
            } else {
                vec![None]
            };
            details.into_iter().map(|detail| (s.id.clone(), detail))
        })
        .collect()
}

/// Edits the skill's pick, creating it at the group rating `floor`. Clamps points
/// to what the rating and specializations allow, and drops a pick that no longer
/// adds anything to its group.
fn edit_skill(
    character: &mut Character,
    id: &str,
    detail: Option<&str>,
    floor: u8,
    change: impl FnOnce(&mut SkillPick),
) {
    let skills = &mut character.skills;
    let i = match skills
        .iter()
        .position(|p| p.id == id && p.detail.as_deref() == detail)
    {
        Some(i) => i,
        None => {
            skills.push(SkillPick {
                id: id.to_string(),
                detail: detail.map(str::to_string),
                rating: floor,
                ..SkillPick::default()
            });
            skills.len() - 1
        }
    };
    let pick = &mut skills[i];
    change(pick);
    let specs = pick.specializations.len() + pick.custom_specializations.len();
    pick.points = pick.points.min(pick.rating.saturating_sub(floor));
    pick.specialization_points = pick.specialization_points.min(specs as u8);
    // A free priority skill keeps its pick: the free list needs one entry per skill.
    let free = character
        .magic
        .as_ref()
        .is_some_and(|m| m.free_skills.iter().any(|s| s == id));
    if pick.rating <= floor && specs == 0 && !free {
        skills.remove(i);
    }
}
