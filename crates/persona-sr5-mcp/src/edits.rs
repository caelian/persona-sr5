use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::path::PathBuf;

mod career;
mod contacts;
mod creation;
mod gear_details;
mod gear_use;
mod initiation;
mod lifestyles;
mod magic;
mod quality_picks;
mod ratings;

use persona_sr5_core::character::{
    Appearance, Career, Character, ComplexFormPick, Contact, ContactPayment, ContactService,
    Creation, CreationMethod, DrugPhase, Entry, Essence, Formula, GearPick, Grip, InPlay, Income,
    Initiation, KnowledgeKind, Level, Loaded, MENTOR_SPIRIT, MagicalGroup, MentorSide, Penalty,
    Picked, Portrait, PowerPick, Priority, QualityPick, RitualPick, Side, SkillPick, SpritePick,
    Stricture, WeaponModification, is_way, unknown_detail,
};
use persona_sr5_core::edit::{self, gear, qualities};
use persona_sr5_core::names::{choice_name, listed_specialization};
use persona_sr5_core::profiles::Profiles;
use persona_sr5_core::rules::{
    Attribute, CORE_BOOK, Category, Gear, GearCategory, GearChoice, Grade, LifestyleCategory,
    LimbPlace, MatrixAttribute, Quality, QualityId, Rules, SkillId, SpellCategory, Weapon,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// An edit that changes more than the value it sets. Ratings are final ratings; ranks take
/// free points while there are any and cost Karma after that. A place in a list counts from 0, as
/// the edits before have left it; what is added goes to its end.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(
    tag = "edit",
    rename_all = "kebab-case",
    rename_all_fields = "kebab-case",
    deny_unknown_fields
)]
pub enum Edit {
    SetName {
        name: String,
    },
    /// What others see, one trait at a time and in any words; empty for nothing.
    SetLook {
        look: Appearance,
        text: String,
    },
    /// Replaces the text on what the character is like, of any length; a line break begins a new
    /// paragraph.
    SetDescription {
        text: String,
    },
    /// Replaces the text on the character's life so far, like `set-description`.
    SetBackground {
        text: String,
    },
    /// The picture of the character. It is cut to 4:5, where a wide one loses its sides and a tall
    /// one its lower part, and kept with the character.
    SetPortrait {
        /// Full path of a JPEG, PNG or WebP file; absent for no picture.
        file: Option<PathBuf>,
    },
    /// Ends creation, once the player says so and the `problems` have no errors. Tell the player
    /// about the warnings before: what is unspent can be lost. Its limits no longer apply, points and priorities
    /// are fixed, and each edit that raises, learns or buys something pays the career price in
    /// Karma or nuyen and logs that in `career`. Undoing such an edit gives it back. Sprites
    /// change without Karma or log.
    StartCareer {},
    /// Back to the character as created: drops the log and all that came since. Only when the
    /// player asks for it.
    EndCareer {},
    /// Notes what the player rolled for starting nuyen, once the career has started: the dice of
    /// the primary lifestyle at creation, as many D6 as its `starting-nuyen` says. The nuyen come
    /// on top of what is left from creation. The player rolls, never make up a result.
    SetStartingRoll {
        /// The sum of the dice, before it is multiplied; 0 takes the roll back.
        roll: u8,
    },
    /// Logs what came in during play: Karma, nuyen and points of reputation the gamemaster
    /// awards; below zero for what was lost. Earned Karma gives Street Cred by itself.
    AddReward {
        /// What for.
        #[serde(default)]
        note: String,
        #[serde(default)]
        karma: i32,
        #[serde(default)]
        nuyen: i32,
        /// Money that isn't nuyen, on top of them.
        other_currency: Option<edit::Sum>,
        #[serde(default)]
        street_cred: i32,
        #[serde(default)]
        notoriety: i32,
        #[serde(default)]
        public_awareness: i32,
    },
    /// Gives up 2 Street Cred for good to remove 1 Notoriety; that of Bad Rep stays. Only when
    /// the player asks for it.
    ClearName {},
    /// A month passes in play, when the player says so: brings the salary of a day job and what a
    /// trust fund pays, takes a month off homes paid for longer and pays the rent of the others,
    /// the food of symbiotes and the dues of magical groups, except what is `unpaid`. Each is
    /// logged.
    PassMonth {
        /// The places in `lifestyle` of bolt holes used this month, be it for a day. Only those
        /// cost anything, and always the whole month; ask the player.
        #[serde(default)]
        used: Vec<usize>,
        /// What was rolled for the homes that roll something every month. The player and the
        /// gamemaster roll, never make up a result.
        #[serde(default)]
        rolls: Vec<edit::HomeRolls>,
        #[serde(default)]
        unpaid: edit::Unpaid,
        /// Income that doesn't come this month, such as the salary of a job neglected or lost, or a
        /// trust fund held back, which then doesn't pay its lifestyle either. The gamemaster
        /// decides.
        #[serde(default)]
        withheld: Vec<Income>,
        /// Needed for a trust fund that pays by dice: the sum of its 3D6 or 6D6, before × 100.
        #[serde(default)]
        fund_roll: u8,
    },
    /// Pays back rent that is `owed` for a home, or the `debt` of `career` for homes since lost.
    PayDebt {
        /// Its place in `lifestyle`; absent for the debt.
        lifestyle: Option<usize>,
        nuyen: u32,
    },
    /// Sets how much of a currency one nuyen is, which the character keeps. Only for the player's
    /// own currencies and those of `currencies` without `per-nuyen`, and needed before their first
    /// use; the player or the gamemaster names the rate. What is in the log keeps its rate.
    SetRate {
        /// Its id, or the player's own as `{ custom = "..." }`.
        currency: Picked,
        per_nuyen: f64,
    },
    /// Changes nuyen into another currency in play, or back, for a `fee` in percent off what one
    /// gets. What is left from creation is changed like this too. `remove-reward` takes it back.
    Exchange {
        /// From `currencies`, or the player's own as `{ custom = "..." }`.
        currency: Picked,
        given: edit::Given,
        #[serde(default)]
        fee: u8,
    },
    /// Has the nuyen of a purchase, sale or bill in the log paid in another currency at its rate.
    /// Scrip only pays at its own corporation; elsewhere `exchange` it for nuyen first.
    PayIn {
        /// Its place in the `log` of `career`; absent for the newest.
        entry: Option<usize>,
        /// From `currencies`, or the player's own as `{ custom = "..." }`; absent for nuyen after
        /// all.
        currency: Option<Picked>,
        /// In percent, on top of what is paid or off what a sale brings.
        #[serde(default)]
        fee: u8,
    },
    /// Logs Essence lost in play by other means than an implant, such as Essence Drain; Magic or
    /// Resonance go with it. New implants can't use it up. `remove-reward` takes it back.
    LoseEssence {
        /// What took it.
        #[serde(default)]
        note: String,
        /// In points, at most `essence-left`.
        essence: Essence,
    },
    /// Drops an entry of the log that is no purchase.
    RemoveReward {
        /// Its place in the `log` of `career`.
        entry: usize,
    },
    /// The rule profile to follow, by name; its books and rule options apply where the
    /// character has none of its own. Absent for none.
    SetProfile {
        name: Option<String>,
    },
    /// Allows a book besides Core, or not; also against the profile. What the character has from
    /// it stays and becomes a problem.
    AllowBook {
        id: String,
        on: bool,
    },
    /// Picks a rule option's choice, `raw` for the rules as written, or its `default` if it has
    /// one; absent to follow the profile, without one the default or else the rules as written.
    /// The other edits of a call still go by the old rules.
    SetRuleOption {
        id: String,
        choice: Option<String>,
    },
    /// Keeps the ranks above the metatype's minimums, up to its maximums.
    SetMetatype {
        id: String,
    },
    /// The hand without a penalty on attacks; the `second-` ones with a second pair of arms.
    SetMainHand {
        side: Side,
    },
    /// Sum to Ten and point-buy need the book `book/rf`.
    SetMethod {
        method: CreationMethod,
    },
    /// The play level; point-buy has none.
    SetLevel {
        level: Level,
    },
    /// With the Priority method the column that had the letter takes this one's old letter.
    SetPriority {
        column: Column,
        letter: Priority,
    },
    /// Absent for a mundane character.
    SetMagicType {
        id: Option<String>,
    },
    /// The skill group an aspected magician uses.
    SetAspect {
        id: String,
    },
    SetTradition {
        id: Option<String>,
    },
    /// A skill the magic priority gives at its rating.
    AddFreeSkill {
        id: SkillId,
    },
    /// The skill keeps its rating.
    RemoveFreeSkill {
        id: SkillId,
    },
    /// The spell's `version` says whether it needs an `attribute` or a `detail`. Free ones come
    /// first, more cost Karma.
    LearnSpell {
        pick: Formula,
    },
    ForgetSpell {
        pick: Formula,
    },
    /// A spell's alchemical version, learned apart from it.
    LearnPreparation {
        pick: Formula,
    },
    ForgetPreparation {
        pick: Formula,
    },
    LearnRitual {
        pick: RitualPick,
    },
    ForgetRitual {
        pick: RitualPick,
    },
    /// Magic items that initiates of an art can make. Costs as much as a preparation.
    LearnEnchantment {
        /// From `enchantments`.
        id: String,
    },
    ForgetEnchantment {
        id: String,
    },
    /// What makes more of an adept power, for initiates on the Way; 2 Karma.
    LearnEnhancement {
        /// From `enhancements`.
        id: String,
    },
    ForgetEnhancement {
        id: String,
    },
    LearnComplexForm {
        pick: ComplexFormPick,
    },
    ForgetComplexForm {
        pick: ComplexFormPick,
    },
    /// The sprite's Level is the Resonance.
    RegisterSprite {
        pick: SpritePick,
    },
    SetSpriteTasks {
        /// Its place in `sprite`.
        sprite: usize,
        tasks: u8,
    },
    RemoveSprite {
        /// Its place in `sprite`.
        sprite: usize,
    },
    /// The free spells given up for Karma that only mastery qualities can use.
    SetSwappedSpells {
        spells: u8,
    },
    /// The Power Points a mystic adept buys with Karma; in play too, unless
    /// `option/power-points-in-play` is `raw`.
    SetPowerPoints {
        points: u8,
    },
    /// Reaches the next initiate grade: at most Magic, for 10 + grade x 3 Karma. At creation only
    /// for prime runners, unless `option/initiation-at-creation` is `any-level`.
    /// A group, an ordeal and schooling each take 10 % off; schooling costs 10,000 nuyen.
    Initiate {
        /// From `metamagics`; `metamagic/power-point` for a Power Point instead. An entry with a
        /// `ritual` is an art and gives that ritual.
        metamagic: String,
        #[serde(default)]
        group: bool,
        #[serde(default)]
        ordeal: bool,
        #[serde(default)]
        schooling: bool,
    },
    /// Reaches the next grade of a technomancer's submersion: at most Resonance, for
    /// 10 + grade x 3 Karma. At creation only like `initiate`.
    Submerge {
        /// From `echoes`.
        echo: String,
        /// With a submersion group, also called virtual tribe: 10 % off. Not stored as a group.
        #[serde(default)]
        group: bool,
        /// After a submersion task, a Resonance Realm Search: 20 % off.
        #[serde(default)]
        task: bool,
    },
    /// Changes what made a grade cheaper, and with it what was paid; in play not of those from
    /// creation. For submersion `ordeal` is the task, and there is no schooling.
    SetInitiation {
        grade: u8,
        group: Option<bool>,
        ordeal: Option<bool>,
        schooling: Option<bool>,
    },
    /// Bonds the character to a magical group with the ritual Group Bond, for 5 Karma. Without
    /// one, now or earlier, no initiation gets the discount for a group.
    JoinGroup {
        group: MagicalGroup,
    },
    /// Bonds the character to a printed society, as `join-group` does: with its name and its dues.
    /// Where the books name no amount there are none; its notes tell what is due.
    JoinSociety {
        /// From `magical-societies`.
        id: String,
    },
    /// Changes what is known of a magical group; free, and not logged in play.
    SetGroup {
        /// Its place in `group` of `magic`.
        group: usize,
        name: Option<String>,
        /// A month, or a year with `dues-per-year`.
        dues: Option<u32>,
        /// Of the `dues`, from `currencies` or the player's own as `{ custom = "..." }`; absent
        /// beside them for nuyen.
        currency: Option<Picked>,
        dues_per_year: Option<bool>,
        /// All of them; `true` for one that is broken and not atoned for. Each such adds 1 to
        /// the Drain of all magical skills.
        strictures: Option<BTreeMap<Stricture, bool>>,
        /// All of them, at most one for each stricture. Every broken stricture brings all: a point
        /// off Magic, with a Power Point, or off a Physical attribute until atoned for.
        penalties: Option<BTreeSet<Penalty>>,
    },
    LeaveGroup {
        /// Its place in `group` of `magic`.
        group: usize,
        /// In play only: `bought` when a ritual cut the bond for 1 Karma, `given` when the group
        /// itself is over, else joining it is taken back. What broken strictures took off
        /// attributes is lost for good, unless joining is taken back; Karma raises it again.
        in_play: Option<InPlay>,
    },
    /// Takes back the newest grade of initiation or submersion, Karma and nuyen included; in play none from creation.
    TakeBackInitiation {},
    SetAttribute {
        attribute: Attribute,
        rating: Option<u8>,
        /// How many of the ranks points pay for.
        points: Option<u8>,
    },
    /// Members below the rating rise to it, those above stay. In point-buy Persona sees by itself
    /// what is cheapest as a group: equal ratings set one by one become one, and a member set
    /// below its group lowers that.
    SetSkillGroup {
        id: String,
        rating: u8,
    },
    /// Rating 0 without a specialization removes the skill.
    SetSkill {
        id: SkillId,
        /// What a "(specific)" skill is for, e.g. the id of the exotic weapon, or of the quality
        /// that is a natural one.
        detail: Option<Picked>,
        rating: Option<u8>,
        /// How many of the ranks points pay for.
        points: Option<u8>,
        /// Ids; replaces the ones it has.
        specializations: Option<Vec<String>>,
        /// Not listed in the rules; replaces the ones it has.
        custom_specializations: Option<Vec<String>>,
        /// How many of the specializations points pay for.
        specialization_points: Option<u8>,
    },
    /// Adds the knowledge or language skill if there is none of the name.
    SetKnowledge {
        /// An id of `knowledge-skills`, or `{ "custom": "..." }` for one that isn't listed.
        name: Picked,
        new_name: Option<Picked>,
        /// Needed for a new one that isn't listed.
        kind: Option<KnowledgeKind>,
        rating: Option<u8>,
        /// How many of the ranks points pay for.
        points: Option<u8>,
        /// Languages only; a native language has no rating.
        native: Option<bool>,
        /// Whether it can't be learned without reading: in play, for illiterate characters only,
        /// who pay more for it.
        needs_reading: Option<bool>,
        /// Ids listed for the skill; replaces the ones it has. One at creation, those in
        /// `custom-specializations` included, none for a native language.
        specializations: Option<Vec<String>>,
        /// Not listed for the skill; replaces the ones it has. A listed one in brackets stands
        /// for a name to fill in here, "Texas Rattlers" for "[Team]", or for an id of the skill
        /// that `answers` it.
        custom_specializations: Option<Vec<String>>,
        /// How many of the specializations points pay for.
        specialization_points: Option<u8>,
    },
    /// Also removes the qualities that name it.
    RemoveKnowledge {
        name: Picked,
    },
    AddContact {
        /// An id of `contact-roles`, or `{ "custom": "..." }` for one that isn't listed.
        role: Option<Picked>,
        /// What they are called; may be left out.
        #[serde(default)]
        name: String,
        connection: u8,
        loyalty: u8,
        /// Whatever the player wants to remember about them.
        #[serde(default)]
        notes: String,
        /// In play only. Ask the player: `given` for one met there, else it costs Connection
        /// + Loyalty in Karma.
        in_play: Option<InPlay>,
    },
    /// A whole organization as a contact. Its Karma counts as that of positive qualities.
    AddOrganization {
        /// An id of `organizations`, or `{ "custom": "..." }` for one that isn't listed.
        organization: Picked,
        /// What an organization that isn't listed costs: ask the player.
        #[serde(default)]
        karma: u8,
        /// Its name, such as that of the gang; may be left out.
        #[serde(default)]
        name: String,
        /// In play only. Ask the player: `given` for no Karma.
        in_play: Option<InPlay>,
    },
    /// In play free of Karma, but new ratings are logged.
    SetContact {
        /// Its place in `contact`.
        contact: usize,
        /// As for a new one; `{ "custom": "" }` for none. Not for an organization.
        role: Option<Picked>,
        name: Option<String>,
        connection: Option<u8>,
        loyalty: Option<u8>,
        /// What they mostly do; of an organization only `legwork` or `networking`.
        service: Option<ContactService>,
        /// Family: 1 Karma more at creation. Not for an organization.
        family: Option<bool>,
        /// Blackmailed by the character: 2 Karma more at creation. Not for an organization.
        blackmail: Option<bool>,
        /// How they like to be paid.
        payment: Option<ContactPayment>,
        /// In play only: the chips they owe the character now, below zero those the character
        /// owes them. Not with an organization or someone blackmailed. Doing family a favor
        /// earns 1 less.
        chips: Option<i16>,
        /// Replaces those there are; empty for none.
        notes: Option<String>,
    },
    /// In play only: spends the chips a contact owes to raise their Loyalty by 1, as many as
    /// the new Loyalty, 1 less for family. Takes as many weeks as the new Loyalty.
    /// Lowering the Loyalty again with `set-contact` returns what was spent.
    ImproveLoyalty {
        /// Its place in `contact`.
        contact: usize,
        /// Ask the player: for every 2 points of Notoriety above Street Cred it costs 1 `karma`
        /// or 2 `chips` more.
        surcharge: edit::Surcharge,
    },
    RemoveContact {
        /// Its place in `contact`.
        contact: usize,
        /// In play only: `given` for one that was lost, else adding it is taken back.
        in_play: Option<InPlay>,
    },
    /// In play a positive one costs twice its Karma, a negative one nothing. Ways, the mentor
    /// spirit and the drake qualities have edits of their own.
    AddQuality {
        pick: Box<QualityPick>,
        /// In play only: `given` for one from the gamemaster.
        in_play: Option<InPlay>,
    },
    /// Changes the rating, parts, choice or detail of a quality: `pick` is all of the new one, with
    /// the same `id`. In play a better level costs twice the difference in Karma.
    SetQuality {
        /// Its place in `quality`.
        quality: usize,
        pick: Box<QualityPick>,
        /// In play only: `given` when the gamemaster changed it, `bought` to pay for a level
        /// lost again that was gained in play.
        in_play: Option<InPlay>,
    },
    /// In play a negative one costs twice its Karma to be rid of.
    RemoveQuality {
        id: QualityId,
        /// Its place in `quality`, for one that is there more than once.
        quality: Option<usize>,
        /// In play only: `given` when it was lost or the gamemaster took it, `bought` to buy off
        /// one that was gained in play.
        in_play: Option<InPlay>,
    },
    /// An adept's Way (a quality); absent for none.
    SetWay {
        id: Option<QualityId>,
        /// In play only: `given` when the gamemaster gave it or it was lost, else a new one costs
        /// its listed Karma, the Burnout's Way none. `bought` pays for it and keeps the log of
        /// one that was gained in play.
        in_play: Option<InPlay>,
    },
    /// Of the Way that brings one, else of the Mentor Spirit quality, which this adds or
    /// removes.
    SetMentor {
        id: Option<String>,
        /// In play only: `given` when the gamemaster gave it or it was lost, else a new one costs
        /// Karma. `bought` pays for it and keeps the log of one that was gained in play.
        in_play: Option<InPlay>,
    },
    /// The mentor advantage a mystic adept chose.
    SetMentorSide {
        side: Option<MentorSide>,
    },
    /// The `all-choice` or `magician-choice` of the mentor; absent to clear one it doesn't offer.
    SetMentorAdvantage {
        advantage: Option<String>,
    },
    /// The skill the mentor's advantage is for, from its `skill-choice`; absent to clear one it
    /// doesn't offer.
    SetMentorSkill {
        skill: Option<SkillId>,
    },
    /// `quality/drake` or the latent drake quality; absent for none.
    SetDrake {
        id: Option<QualityId>,
    },
    SetDrakeType {
        id: String,
    },
    /// The Karma of the Drake quality that is still owed; until it is paid there is no dracoform.
    SetDrakeOwed {
        karma: u8,
    },
    /// The element of the Elemental Attack; absent for the free one of the drake.
    SetDrakeElement {
        id: Option<String>,
    },
    /// Buys a power of the dracoform this many times; 0 removes it.
    SetDrakePower {
        id: String,
        times: u8,
    },
    /// Discounted by the Way when only that makes it affordable.
    AddPower {
        pick: PowerPick,
    },
    SetPower {
        /// Its place in `power`.
        power: usize,
        /// Not of one that a mentor or tradition gives.
        level: Option<u8>,
        /// The Way halves the cost of one level.
        way: Option<bool>,
    },
    RemovePower {
        /// Its place in `power`.
        power: usize,
    },
    /// The Karma turned into nuyen.
    SetGearKarma {
        karma: u8,
    },
    /// Buys an item, or a part for the item at the place `into`. The rating of a qi focus
    /// follows from its `power`.
    BuyGear {
        pick: Box<GearPick>,
        #[serde(default)]
        into: gear::Place,
        /// In play only. Ask the player what was paid: `{ "paid": nuyen }`, or `given` for
        /// nothing; else it is the list price.
        in_play: Option<InPlay>,
    },
    /// Changes the power in a qi focus, and with it the Force.
    SetFocusPower {
        place: gear::Place,
        power: PowerPick,
        /// In play only, as for `buy-gear` and, for a lower one, `remove-gear`.
        in_play: Option<InPlay>,
    },
    /// Parts that share the rating follow; not for a qi focus.
    SetGearRating {
        place: gear::Place,
        rating: u8,
        /// In play only, as for `buy-gear` and, for a lower one, `remove-gear`.
        in_play: Option<InPlay>,
    },
    /// How many are bought; of parts only spare clips and speed loaders can be several.
    SetGearQuantity {
        place: gear::Place,
        quantity: u8,
        /// In play only, as for `buy-gear` and, for a lower one, `remove-gear`.
        in_play: Option<InPlay>,
    },
    /// The price for one of an item with a `max-cost`.
    SetGearPrice {
        place: gear::Place,
        price: u32,
    },
    /// Of an implant, which its parts share.
    SetGrade {
        place: gear::Place,
        grade: Grade,
        /// In play only, as for `buy-gear` and, for a lower one, `remove-gear`.
        in_play: Option<InPlay>,
    },
    /// What the item is made for; an item takes only one of these.
    SetGearPurpose {
        place: gear::Place,
        /// The class of weapon, of ammunition.
        class: Option<GearCategory>,
        /// The spells, of a focus.
        spells: Option<SpellCategory>,
        /// The type of spirit, of a focus.
        spirit: Option<String>,
        /// The vehicle or weapon, of an autosoft.
        model: Option<String>,
    },
    /// A cyberlimb's Strength and Agility before enhancements, from 3 up to the natural
    /// maximum. One that is on the new `side` trades places with it.
    CustomizeLimb {
        place: gear::Place,
        strength: Option<u8>,
        agility: Option<u8>,
        side: Option<Side>,
        /// In play only, as for `buy-gear` and, for a lower one, `remove-gear`.
        in_play: Option<InPlay>,
    },
    /// What a weapon is held in, or the arm an implanted one is in; usually the main hand, or
    /// both for `two-handed` ones.
    SetWeaponHand {
        place: gear::Place,
        hand: Grip,
    },
    /// Loads a weapon with ammunition of the character, or unloads it without `ammo`. A
    /// weapon with a grenade launcher holds one kind for each.
    LoadWeapon {
        place: gear::Place,
        /// Its place in `gear`.
        ammo: Option<usize>,
        /// Only for this one of the item's `weapons`, e.g. to unload just the grenade launcher.
        way: Option<usize>,
    },
    /// Puts it on or takes it off, or switches an implant and what doesn't work beside it;
    /// starts or stops a skillsoft, an autosoft or a program in what runs it.
    SwitchGear {
        place: gear::Place,
        on: bool,
    },
    /// Marks a fake SIN as burned, once a check in play has found it out: every further use fails,
    /// at least in that country. Or takes that back.
    BurnSin {
        place: gear::Place,
        on: bool,
    },
    /// Sets what a dose of the drug does to the character; without `taken` nothing. Afterwards is
    /// for those that do something once they have worn off.
    TakeDrug {
        place: gear::Place,
        taken: Option<DrugPhase>,
    },
    /// Switches the WiFi of an item with `wifi-effects`, `wifi-with`, `skillsofts`, `aim`,
    /// `smartlink` or `wifi-accuracy`; it is on when bought.
    SwitchWifi {
        place: gear::Place,
        on: bool,
    },
    /// Makes the device a slave of the commlink or cyberdeck, whose Firewall it then defends
    /// with, or stops that; see `values.network`. A vehicle is one of the rigger console if there
    /// is one, whose autosofts and programs it uses while it runs none of its own.
    SlaveGear {
        /// Its place in `gear`.
        item: usize,
        on: bool,
    },
    /// Puts one of several rigger consoles to use; until then it is the one with the highest
    /// Device Rating. Slaves and what they share go by it.
    UseConsole {
        /// Its place in `gear`.
        console: usize,
    },
    /// Runs the character's persona on a commlink, cyberdeck or rigger console; without a place
    /// it is on the best one, a deck before a console before a commlink, and a technomancer's is
    /// the living persona. See `values.matrix`.
    RunPersona {
        place: Option<gear::Place>,
    },
    /// Gives one of a cyberdeck's Matrix attributes the value at `step` of its attribute array,
    /// 0 being the highest; the attribute that had it gets the other value.
    ArrangeDeck {
        place: gear::Place,
        attribute: MatrixAttribute,
        step: usize,
    },
    /// Raises one Matrix attribute of a cyberdeck by 1 in place of another, or without an
    /// `attribute` none; only for a character with the quality Overclocker.
    OverclockDeck {
        place: gear::Place,
        attribute: Option<MatrixAttribute>,
    },
    /// Sets the `detail` of an item that has one, e.g. what a fake licence is for, or that of
    /// the character's exotic skill an exotic weapon is used with.
    NameGear {
        place: gear::Place,
        detail: Picked,
    },
    /// Gives a weapon the Special Modifications the quality of that name allows, in place of
    /// those it has: `damage` takes 2 points, each other one 1; repeated ones add up.
    ModifyWeapon {
        place: gear::Place,
        modifications: Vec<WeaponModification>,
    },
    /// Bonds a focus, for Karma, or ends the bond.
    BondFocus {
        place: gear::Place,
        on: bool,
        /// In play only. Ask the player: `given` for a bond broken in play, which returns no
        /// Karma, else bonding it is taken back; `bought` to bond one again after that.
        in_play: Option<InPlay>,
    },
    /// The Essence of an implant that goes in play stays lost, but for one taken back: new
    /// implants use up that `essence-hole` before they cost more.
    RemoveGear {
        place: gear::Place,
        /// In play only. Ask the player: `{ "sold": nuyen }`, usually 25 % of the list price;
        /// `given` for lost or used up; else buying it is taken back, as a whole and with what
        /// was paid.
        in_play: Option<InPlay>,
    },
    /// For a month and one person until set-lifestyle; the first lifestyle is the primary one.
    AddLifestyle {
        id: String,
    },
    SetLifestyle {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        /// Drops what the new one can't have.
        id: Option<String>,
        /// What the player calls the home; empty for nothing.
        name: Option<String>,
        /// Paid in advance.
        months: Option<u8>,
        /// Bought for good, for 100 months.
        permanent: Option<bool>,
        /// Everyone who lives there, the character included.
        people: Option<u8>,
        /// The 1D6 lifestyle points of a lifestyle with `rolls-points`.
        rolled: Option<u8>,
        /// In play only: `given` when what is less was used up or lost, else a purchase is
        /// taken back; `{ "sold": nuyen }` for a permanent one.
        in_play: Option<InPlay>,
    },
    SetPrimaryLifestyle {
        /// Its place in `lifestyle`.
        lifestyle: usize,
    },
    RemoveLifestyle {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        /// In play only: `given` when what is less was used up or lost, else a purchase is
        /// taken back; `{ "sold": nuyen }` for a permanent one.
        in_play: Option<InPlay>,
    },
    /// Raises a category by levels bought with a lifestyle point each; needs the book `book/rf`.
    RaiseLifestyle {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        category: LifestyleCategory,
        /// In all, not on top of those raised before.
        levels: u8,
    },
    /// Adds a lifestyle option for the home, or for one asset in it.
    AddLifestyleOption {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        /// The asset's place in the `entertainment` of the home.
        entertainment: Option<usize>,
        id: String,
    },
    RemoveLifestyleOption {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        /// The asset's place in the `entertainment` of the home.
        entertainment: Option<usize>,
        id: String,
        /// In play only: `given` when what is less was used up or lost, else a purchase is
        /// taken back; `{ "sold": nuyen }` for a permanent one.
        in_play: Option<InPlay>,
    },
    /// Adds an asset, service or outing. Bought without points when those have run out and the
    /// rules allow that.
    AddEntertainment {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        id: String,
        /// Which bar, club, city, item or sport; for those that are `named`.
        detail: Option<String>,
    },
    SetEntertainment {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        /// Its place in the `entertainment` of the home.
        entertainment: usize,
        /// The lifestyle points of one with `max-points`.
        points: Option<u8>,
        /// Pays nuyen instead of lifestyle points; needs the book `book/ht`.
        without_points: Option<bool>,
    },
    RemoveEntertainment {
        /// Its place in `lifestyle`.
        lifestyle: usize,
        /// Its place in the `entertainment` of the home.
        entertainment: usize,
        /// In play only: `given` when what is less was used up or lost, else a purchase is
        /// taken back; `{ "sold": nuyen }` for a permanent one.
        in_play: Option<InPlay>,
    },
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Column {
    Metatype,
    Attributes,
    Magic,
    Skills,
    Resources,
}

/// Makes the edits in order, up to the first that can't be made.
pub fn apply(
    rules: &Rules,
    profiles: &Result<Profiles, String>,
    c: &mut Character,
    edits: &[Edit],
) -> Result<(), String> {
    for (i, edit) in edits.iter().enumerate() {
        let before = c.clone();
        let how = in_play(c, edit).and_then(|how| {
            make(rules, profiles, c, edit)?;
            Ok(how)
        });
        let how = how.map_err(|e| format!("edit {}: {e}", i + 1))?;
        // The next one goes by what this one has left.
        c.settle_as(&before, rules, how);
    }
    Ok(())
}

/// What an edit may say about play.
enum Kind {
    /// What creation gives or takes: that stays as it was in play.
    Creation,
    Plain,
    /// How it came about in play, for what nuyen don't buy.
    Given(Option<InPlay>),
    /// The same for goods.
    Goods(Option<InPlay>),
}

/// Names every edit, so that a new one can't be forgotten here.
fn kind(edit: &Edit) -> Kind {
    match edit {
        Edit::SetMetatype { .. }
        | Edit::SetMethod { .. }
        | Edit::SetLevel { .. }
        | Edit::SetPriority { .. }
        | Edit::SetMagicType { .. }
        | Edit::SetAspect { .. }
        | Edit::AddFreeSkill { .. }
        | Edit::RemoveFreeSkill { .. }
        | Edit::SetSwappedSpells { .. }
        | Edit::SetGearKarma { .. } => Kind::Creation,
        Edit::SetAttribute {
            points: Some(_), ..
        } => Kind::Creation,
        Edit::SetSkill {
            points,
            specialization_points,
            ..
        }
        | Edit::SetKnowledge {
            points,
            specialization_points,
            ..
        } if points.is_some() || specialization_points.is_some() => Kind::Creation,
        Edit::AddContact { in_play, .. }
        | Edit::AddOrganization { in_play, .. }
        | Edit::RemoveContact { in_play, .. }
        | Edit::LeaveGroup { in_play, .. }
        | Edit::AddQuality { in_play, .. }
        | Edit::SetQuality { in_play, .. }
        | Edit::RemoveQuality { in_play, .. }
        | Edit::SetWay { in_play, .. }
        | Edit::SetMentor { in_play, .. }
        | Edit::BondFocus { in_play, .. } => Kind::Given(*in_play),
        Edit::BuyGear { in_play, .. }
        | Edit::SetFocusPower { in_play, .. }
        | Edit::SetGearRating { in_play, .. }
        | Edit::SetGearQuantity { in_play, .. }
        | Edit::SetGrade { in_play, .. }
        | Edit::CustomizeLimb { in_play, .. }
        | Edit::RemoveGear { in_play, .. }
        | Edit::SetLifestyle { in_play, .. }
        | Edit::RemoveLifestyle { in_play, .. }
        | Edit::RemoveLifestyleOption { in_play, .. }
        | Edit::RemoveEntertainment { in_play, .. } => Kind::Goods(*in_play),
        Edit::SetName { .. }
        | Edit::SetLook { .. }
        | Edit::SetDescription { .. }
        | Edit::SetBackground { .. }
        | Edit::SetPortrait { .. }
        | Edit::StartCareer { .. }
        | Edit::EndCareer { .. }
        | Edit::SetStartingRoll { .. }
        | Edit::AddReward { .. }
        | Edit::ClearName { .. }
        | Edit::PassMonth { .. }
        | Edit::PayDebt { .. }
        | Edit::SetRate { .. }
        | Edit::Exchange { .. }
        | Edit::PayIn { .. }
        | Edit::LoseEssence { .. }
        | Edit::RemoveReward { .. }
        | Edit::SetProfile { .. }
        | Edit::AllowBook { .. }
        | Edit::SetRuleOption { .. }
        | Edit::SetMainHand { .. }
        | Edit::SetTradition { .. }
        | Edit::LearnSpell { .. }
        | Edit::ForgetSpell { .. }
        | Edit::LearnPreparation { .. }
        | Edit::ForgetPreparation { .. }
        | Edit::LearnRitual { .. }
        | Edit::ForgetRitual { .. }
        | Edit::LearnEnchantment { .. }
        | Edit::ForgetEnchantment { .. }
        | Edit::LearnEnhancement { .. }
        | Edit::ForgetEnhancement { .. }
        | Edit::LearnComplexForm { .. }
        | Edit::ForgetComplexForm { .. }
        | Edit::RegisterSprite { .. }
        | Edit::SetSpriteTasks { .. }
        | Edit::RemoveSprite { .. }
        | Edit::SetPowerPoints { .. }
        | Edit::Initiate { .. }
        | Edit::Submerge { .. }
        | Edit::SetInitiation { .. }
        | Edit::JoinGroup { .. }
        | Edit::JoinSociety { .. }
        | Edit::SetGroup { .. }
        | Edit::TakeBackInitiation { .. }
        | Edit::SetAttribute { .. }
        | Edit::SetSkillGroup { .. }
        | Edit::SetSkill { .. }
        | Edit::SetKnowledge { .. }
        | Edit::RemoveKnowledge { .. }
        | Edit::SetContact { .. }
        | Edit::ImproveLoyalty { .. }
        | Edit::SetMentorSide { .. }
        | Edit::SetMentorAdvantage { .. }
        | Edit::SetMentorSkill { .. }
        | Edit::SetDrake { .. }
        | Edit::SetDrakeType { .. }
        | Edit::SetDrakeOwed { .. }
        | Edit::SetDrakeElement { .. }
        | Edit::SetDrakePower { .. }
        | Edit::AddPower { .. }
        | Edit::SetPower { .. }
        | Edit::RemovePower { .. }
        | Edit::SetGearPrice { .. }
        | Edit::SetGearPurpose { .. }
        | Edit::SetWeaponHand { .. }
        | Edit::LoadWeapon { .. }
        | Edit::SwitchGear { .. }
        | Edit::BurnSin { .. }
        | Edit::TakeDrug { .. }
        | Edit::SwitchWifi { .. }
        | Edit::SlaveGear { .. }
        | Edit::UseConsole { .. }
        | Edit::RunPersona { .. }
        | Edit::ArrangeDeck { .. }
        | Edit::OverclockDeck { .. }
        | Edit::NameGear { .. }
        | Edit::ModifyWeapon { .. }
        | Edit::AddLifestyle { .. }
        | Edit::SetPrimaryLifestyle { .. }
        | Edit::RaiseLifestyle { .. }
        | Edit::AddLifestyleOption { .. }
        | Edit::AddEntertainment { .. }
        | Edit::SetEntertainment { .. } => Kind::Plain,
    }
}

/// How the edit is said to have come about in play. Refuses what is only for creation there.
fn in_play(c: &Character, edit: &Edit) -> Result<InPlay, String> {
    let (how, goods) = match kind(edit) {
        Kind::Creation if c.career.is_some() => {
            return Err("only at creation, and the character's career has started".into());
        }
        Kind::Creation | Kind::Plain => (None, false),
        Kind::Given(how) => (how, false),
        Kind::Goods(how) => (how, true),
    };
    let Some(how) = how else {
        return Ok(InPlay::Edited);
    };
    if c.career.is_none() {
        return Err(NOT_STARTED.into());
    }
    if !goods && matches!(how, InPlay::Paid(_) | InPlay::Sold(_)) {
        return Err("only goods are paid or sold for nuyen".into());
    }
    Ok(how)
}

const NOT_STARTED: &str = "the character's career has not started";

fn known(rules: &Rules, category: Category, id: &str) -> Result<(), String> {
    let text = rules.text(category, id);
    text.map(|_| ())
        .ok_or_else(|| format!("no `{id}` in {category}"))
}

/// Refuses the detail that is `unknown`.
fn is_listed(unknown: Option<&str>) -> Result<(), String> {
    unknown.map_or(Ok(()), |id| {
        Err(format!(
            "no detail `{id}` to choose there: own text is `{{ \"custom\": \"...\" }}`"
        ))
    })
}

fn within(what: &str, value: u8, range: RangeInclusive<u8>) -> Result<(), String> {
    if range.contains(&value) {
        return Ok(());
    }
    let (min, max) = range.into_inner();
    Err(format!("{what} must be from {min} to {max}"))
}

/// The entry at a place in one of the character's lists.
fn at<'a, T>(list: &'a [T], place: usize, what: &str) -> Result<&'a T, String> {
    list.get(place)
        .ok_or_else(|| format!("no {what} at {place}, there are {}", list.len()))
}

/// Makes the change, unless that brings an unknown id or a malformed pick.
fn checked(
    rules: &Rules,
    c: &mut Character,
    change: impl FnOnce(&mut Character),
) -> Result<(), String> {
    let before = c.check(rules);
    change(c);
    let problem = c.check(rules).into_iter().find(|p| !before.contains(p));
    problem.map_or(Ok(()), |p| Err(p.text))
}

fn career_of(c: &mut Character) -> Result<&mut Career, String> {
    c.career.as_mut().ok_or(NOT_STARTED.into())
}

/// The edit functions trust their caller, so ids and ranges are checked here; what is only
/// against the creation rules is left to the report.
fn make(
    rules: &Rules,
    profiles: &Result<Profiles, String>,
    c: &mut Character,
    edit: &Edit,
) -> Result<(), String> {
    match edit {
        Edit::SetName { name } => c.name.clone_from(name),
        Edit::SetLook { look, text } => edit::set_look(c, *look, text.clone()),
        Edit::SetDescription { text } => c.description.clone_from(text),
        Edit::SetBackground { text } => c.background.clone_from(text),
        Edit::SetPortrait { file } => {
            let read = file.as_deref().map(|path| {
                Portrait::read(path).map_err(|e| format!("couldn't open {}: {e}", path.display()))
            });
            c.portrait = read.transpose()?;
        }
        Edit::StartCareer { .. }
        | Edit::EndCareer { .. }
        | Edit::SetStartingRoll { .. }
        | Edit::AddReward { .. }
        | Edit::ClearName { .. }
        | Edit::PassMonth { .. }
        | Edit::PayDebt { .. }
        | Edit::SetRate { .. }
        | Edit::Exchange { .. }
        | Edit::PayIn { .. }
        | Edit::RemoveReward { .. }
        | Edit::LoseEssence { .. } => career::make(rules, c, edit)?,
        Edit::AllowBook { .. }
        | Edit::SetRuleOption { .. }
        | Edit::SetProfile { .. }
        | Edit::SetMetatype { .. }
        | Edit::SetMethod { .. }
        | Edit::SetLevel { .. }
        | Edit::SetPriority { .. } => creation::make(rules, profiles, c, edit)?,
        Edit::SetMagicType { .. }
        | Edit::SetAspect { .. }
        | Edit::SetTradition { .. }
        | Edit::AddFreeSkill { .. }
        | Edit::RemoveFreeSkill { .. }
        | Edit::LearnSpell { .. }
        | Edit::ForgetSpell { .. }
        | Edit::LearnPreparation { .. }
        | Edit::ForgetPreparation { .. }
        | Edit::LearnRitual { .. }
        | Edit::ForgetRitual { .. }
        | Edit::LearnEnchantment { .. }
        | Edit::ForgetEnchantment { .. }
        | Edit::LearnEnhancement { .. }
        | Edit::ForgetEnhancement { .. }
        | Edit::LearnComplexForm { .. }
        | Edit::ForgetComplexForm { .. }
        | Edit::RegisterSprite { .. }
        | Edit::SetSpriteTasks { .. }
        | Edit::RemoveSprite { .. }
        | Edit::SetSwappedSpells { .. }
        | Edit::SetPowerPoints { .. }
        | Edit::AddPower { .. }
        | Edit::SetPower { .. }
        | Edit::RemovePower { .. } => magic::make(rules, c, edit)?,
        Edit::Initiate { .. }
        | Edit::Submerge { .. }
        | Edit::SetInitiation { .. }
        | Edit::JoinGroup { .. }
        | Edit::JoinSociety { .. }
        | Edit::SetGroup { .. }
        | Edit::LeaveGroup { .. }
        | Edit::TakeBackInitiation { .. } => initiation::make(rules, c, edit)?,
        Edit::SetAttribute { .. }
        | Edit::SetSkillGroup { .. }
        | Edit::SetSkill { .. }
        | Edit::SetKnowledge { .. }
        | Edit::RemoveKnowledge { .. } => ratings::make(rules, c, edit)?,
        Edit::AddContact { .. }
        | Edit::AddOrganization { .. }
        | Edit::SetContact { .. }
        | Edit::ImproveLoyalty { .. }
        | Edit::RemoveContact { .. } => contacts::make(rules, c, edit)?,
        Edit::AddQuality { .. }
        | Edit::SetQuality { .. }
        | Edit::RemoveQuality { .. }
        | Edit::SetWay { .. }
        | Edit::SetMentor { .. }
        | Edit::SetMentorSide { .. }
        | Edit::SetMentorAdvantage { .. }
        | Edit::SetMentorSkill { .. }
        | Edit::SetDrakeOwed { .. }
        | Edit::SetDrakeElement { .. }
        | Edit::SetDrakePower { .. }
        | Edit::SetDrake { .. }
        | Edit::SetDrakeType { .. } => quality_picks::make(rules, c, edit)?,
        Edit::SetGearKarma { .. }
        | Edit::BuyGear { .. }
        | Edit::SetFocusPower { .. }
        | Edit::SetGearRating { .. }
        | Edit::SetGearQuantity { .. }
        | Edit::SetGearPrice { .. }
        | Edit::SetGrade { .. }
        | Edit::SetGearPurpose { .. }
        | Edit::CustomizeLimb { .. }
        | Edit::NameGear { .. }
        | Edit::ModifyWeapon { .. }
        | Edit::RemoveGear { .. } => gear_details::make(rules, c, edit)?,
        Edit::SetMainHand { .. }
        | Edit::SetWeaponHand { .. }
        | Edit::LoadWeapon { .. }
        | Edit::SwitchGear { .. }
        | Edit::BurnSin { .. }
        | Edit::TakeDrug { .. }
        | Edit::SwitchWifi { .. }
        | Edit::SlaveGear { .. }
        | Edit::UseConsole { .. }
        | Edit::RunPersona { .. }
        | Edit::ArrangeDeck { .. }
        | Edit::OverclockDeck { .. }
        | Edit::BondFocus { .. } => gear_use::make(rules, c, edit)?,
        Edit::AddLifestyle { .. }
        | Edit::SetLifestyle { .. }
        | Edit::SetPrimaryLifestyle { .. }
        | Edit::RemoveLifestyle { .. }
        | Edit::RaiseLifestyle { .. }
        | Edit::AddLifestyleOption { .. }
        | Edit::RemoveLifestyleOption { .. }
        | Edit::AddEntertainment { .. }
        | Edit::SetEntertainment { .. }
        | Edit::RemoveEntertainment { .. } => lifestyles::make(rules, c, edit)?,
    }
    Ok(())
}

fn gear_at<'a>(c: &'a Character, place: &gear::Place) -> Result<&'a GearPick, String> {
    gear::pick_at(&c.gear, place).ok_or_else(|| format!("no gear at {place:?}"))
}

/// The item that the one at `place` is a part of.
fn host_of<'a>(c: &'a Character, place: &gear::Place) -> Option<&'a GearPick> {
    let (_, host) = place.split_last()?;
    gear::pick_at(&c.gear, host)
}
