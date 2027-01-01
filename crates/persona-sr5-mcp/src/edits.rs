use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::path::PathBuf;

mod gear_details;
mod lifestyles;
mod magic;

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
    Attribute, CORE_BOOK, Gear, GearCategory, GearChoice, Grade, LifestyleCategory, LimbPlace,
    MatrixAttribute, Quality, Rules, SpellCategory, Weapon,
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
        id: String,
    },
    /// The skill keeps its rating.
    RemoveFreeSkill {
        id: String,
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
        id: String,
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
        id: String,
        /// Its place in `quality`, for one that is there more than once.
        quality: Option<usize>,
        /// In play only: `given` when it was lost or the gamemaster took it, `bought` to buy off
        /// one that was gained in play.
        in_play: Option<InPlay>,
    },
    /// An adept's Way (a quality); absent for none.
    SetWay {
        id: Option<String>,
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
        skill: Option<String>,
    },
    /// `quality/drake` or the latent drake quality; absent for none.
    SetDrake {
        id: Option<String>,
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

fn known(rules: &Rules, category: &str, id: &str) -> Result<(), String> {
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
        Edit::StartCareer {} => {
            if c.career.is_some() {
                return Err("the career has started already".into());
            }
            edit::start_career(rules, c).map_err(|errors| {
                let errors: Vec<_> = errors.into_iter().map(|p| p.text).collect();
                format!("the character still has errors: {}", errors.join("; "))
            })?;
        }
        Edit::EndCareer {} => {
            career_of(c)?;
            edit::end_career(c);
        }
        Edit::SetStartingRoll { roll } => {
            let dice = career_of(c)?.starting_dice(rules);
            let dice = dice.ok_or("no lifestyle was chosen at creation")?;
            if *roll > 0 {
                within("the roll", *roll, dice.rolls())?;
            }
            edit::set_starting_roll(c, *roll);
        }
        Edit::AddReward {
            note,
            karma,
            nuyen,
            other_currency,
            street_cred,
            notoriety,
            public_awareness,
        } => {
            career_of(c)?;
            let other = other_currency.as_ref().filter(|sum| sum.amount != 0);
            let money = other.map(|sum| edit::reward_money(rules, c, sum));
            let nothing = Entry {
                note: note.clone(),
                ..Entry::default()
            };
            let reward = Entry {
                karma: *karma,
                nuyen: *nuyen,
                money: money.transpose()?,
                street_cred: *street_cred,
                notoriety: *notoriety,
                public_awareness: *public_awareness,
                ..nothing.clone()
            };
            if reward == nothing {
                return Err("a reward has Karma, money or points of reputation".into());
            }
            edit::add_reward(c, reward);
        }
        Edit::ClearName {} => {
            career_of(c)?;
            if !c.can_clear_name(rules) {
                return Err("needs 2 Street Cred and Notoriety that is not from Bad Rep".into());
            }
            edit::clear_name(rules, c);
        }
        Edit::PassMonth {
            used,
            rolls,
            unpaid,
            withheld,
            fund_roll,
        } => {
            let month = edit::Month {
                used: used.clone(),
                rolls: rolls.clone(),
                unpaid: unpaid.clone(),
                withheld: withheld.clone(),
                fund_roll: *fund_roll,
            };
            edit::pass_month(rules, c, &month)?
        }
        Edit::PayDebt { lifestyle, nuyen } => {
            if let Some(place) = lifestyle {
                at(&c.lifestyles, *place, "lifestyle")?;
            }
            edit::pay_debt(c, *lifestyle, *nuyen)?;
        }
        Edit::SetRate {
            currency,
            per_nuyen,
        } => edit::set_rate(rules, c, currency.clone(), (*per_nuyen).into())?,
        Edit::Exchange {
            currency,
            given,
            fee,
        } => edit::exchange(rules, c, currency, *given, *fee)?,
        Edit::PayIn {
            entry,
            currency,
            fee,
        } => {
            let entries = career_of(c)?.log.len();
            let entry = entry.unwrap_or(entries.saturating_sub(1));
            edit::pay_in(rules, c, entry, currency.as_ref(), *fee)?;
        }
        Edit::RemoveReward { entry } => {
            if at(&career_of(c)?.log, *entry, "log entry")?
                .advance
                .is_some()
            {
                return Err("that was bought: take back what it bought instead".into());
            }
            edit::remove_reward(rules, c, *entry);
        }
        Edit::LoseEssence { note, essence } => {
            career_of(c)?;
            edit::lose_essence(rules, c, *essence, note.clone())?;
        }
        Edit::AllowBook { id, on } => {
            let book = rules.books.iter().find(|b| b.id == *id);
            let book = book.ok_or_else(|| format!("no `{id}` in books"))?;
            if book.translation_of.is_some() {
                return Err(format!("`{id}` is a translation, use the original"));
            }
            if id == CORE_BOOK {
                return Err("Core is always allowed".into());
            }
            c.rules.allow_book(id, *on);
        }
        Edit::SetRuleOption { id, choice } => {
            known(rules, "options", id)?;
            if let Some(choice) = choice {
                rules.choice(id, choice)?;
            }
            edit::set_choice(&mut c.rules.choices, id, choice.clone());
        }
        Edit::SetProfile { name } => {
            c.rules.profile = match name {
                Some(name) => {
                    let profile = profiles.as_ref()?.get(name);
                    Some(
                        profile
                            .ok_or_else(|| format!("no profile `{name}`"))?
                            .clone(),
                    )
                }
                None => None,
            };
        }
        Edit::SetMetatype { id } => {
            known(rules, "metatypes", id)?;
            edit::set_metatype(rules, c, id.clone());
        }
        Edit::SetMethod { method } => edit::set_method(rules, c, *method),
        Edit::SetLevel { level } => match edit::creation_parts(&mut c.creation) {
            (_, None) => return Err("point-buy has no play levels".into()),
            (own, _) => *own = Some(*level).filter(|l| *l != Level::Standard),
        },
        Edit::SetPriority { column, letter } => {
            if matches!(c.creation, Creation::PointBuy { .. }) {
                return Err("point-buy has no priorities".into());
            }
            let field = edit::PRIORITY_FIELDS[*column as usize];
            edit::set_priority(rules, c, field, *letter);
        }
        Edit::SetMagicType { id } => {
            if let Some(id) = id {
                known(rules, "magic-types", id)?;
            }
            edit::set_magic_type(rules, c, id.clone());
        }
        Edit::SetAspect { id } => {
            let kind = c.magic.as_ref().map(|m| &m.kind);
            let kind = rules.magic_types.iter().find(|t| Some(&t.id) == kind);
            if !kind.is_some_and(|t| t.aspects.contains(id)) {
                return Err(format!("the magic type has no aspect `{id}`"));
            }
            edit::set_aspect(rules, c, id.clone());
        }
        Edit::SetTradition { id } => {
            if let Some(id) = id {
                known(rules, "traditions", id)?;
            }
            magic::of(c)?;
            edit::set_tradition(rules, c, id.clone());
        }
        Edit::AddFreeSkill { id } => magic::add_free_skill(rules, c, id)?,
        Edit::RemoveFreeSkill { id } => magic::forget(c, |m| &mut m.free_skills, id)?,
        Edit::LearnSpell { pick } => magic::learn(rules, c, |m| &mut m.spells, pick)?,
        Edit::ForgetSpell { pick } => magic::forget(c, |m| &mut m.spells, pick)?,
        Edit::LearnPreparation { pick } => magic::learn(rules, c, |m| &mut m.preparations, pick)?,
        Edit::ForgetPreparation { pick } => magic::forget(c, |m| &mut m.preparations, pick)?,
        Edit::LearnRitual { pick } => magic::learn_ritual(rules, c, pick)?,
        Edit::ForgetRitual { pick } => magic::forget(c, |m| &mut m.rituals, pick)?,
        Edit::LearnEnchantment { id } => {
            magic::learn_technique(rules, c, &rules.enchantments, |m| &mut m.enchantments, id)?
        }
        Edit::ForgetEnchantment { id } => magic::forget(c, |m| &mut m.enchantments, id)?,
        Edit::LearnEnhancement { id } => {
            magic::learn_technique(rules, c, &rules.enhancements, |m| &mut m.enhancements, id)?
        }
        Edit::ForgetEnhancement { id } => magic::forget(c, |m| &mut m.enhancements, id)?,
        Edit::LearnComplexForm { pick } => magic::learn(rules, c, |m| &mut m.complex_forms, pick)?,
        Edit::ForgetComplexForm { pick } => magic::forget(c, |m| &mut m.complex_forms, pick)?,
        Edit::RegisterSprite { pick } => {
            magic::edit_sprites(rules, c, |sprites| sprites.push(pick.clone()))?;
        }
        Edit::SetSpriteTasks { sprite, tasks } => {
            at(&magic::of(c)?.sprites, *sprite, "sprite")?;
            magic::edit_sprites(rules, c, |sprites| sprites[*sprite].tasks = *tasks)?;
        }
        Edit::RemoveSprite { sprite } => {
            let sprites = &mut magic::of(c)?.sprites;
            at(sprites, *sprite, "sprite")?;
            sprites.remove(*sprite);
        }
        Edit::SetSwappedSpells { spells } => magic::set_swapped_spells(rules, c, *spells)?,
        Edit::SetPowerPoints { points } => magic::set_power_points(rules, c, *points)?,
        Edit::Initiate {
            metamagic,
            group,
            ordeal,
            schooling,
        } => {
            let initiation = Initiation {
                metamagic: metamagic.clone(),
                group: *group,
                ordeal: *ordeal,
                schooling: *schooling,
            };
            magic::initiate(rules, c, initiation)?;
        }
        Edit::Submerge { echo, group, task } => {
            let initiation = Initiation {
                metamagic: echo.clone(),
                group: *group,
                ordeal: *task,
                ..Initiation::default()
            };
            magic::initiate(rules, c, initiation)?;
        }
        Edit::SetInitiation {
            grade,
            group,
            ordeal,
            schooling,
        } => {
            within("the grade", *grade, magic::initiation_range(rules, c)?)?;
            let is_echo = c.submerges(rules);
            magic::check_discount(c, *group == Some(true) && !is_echo)?;
            checked(rules, c, |c| {
                edit::set_initiation(c, *grade, |i| {
                    i.group = group.unwrap_or(i.group);
                    i.ordeal = ordeal.unwrap_or(i.ordeal);
                    i.schooling = schooling.unwrap_or(i.schooling);
                });
            })?;
        }
        Edit::JoinGroup { group } => magic::join_group(rules, c, group)?,
        Edit::JoinSociety { id } => magic::join_society(rules, c, id)?,
        Edit::SetGroup {
            group: place,
            name,
            dues,
            currency,
            dues_per_year,
            strictures,
            penalties,
        } => {
            let old = at(&magic::of(c)?.groups, *place, "magical group")?.clone();
            let group = MagicalGroup {
                name: name.as_ref().unwrap_or(&old.name).clone(),
                dues: dues.unwrap_or(old.dues),
                dues_per_year: dues_per_year.unwrap_or(old.dues_per_year),
                currency: match dues {
                    Some(_) => currency.clone(),
                    None => currency.clone().or(old.currency),
                },
                strictures: strictures.as_ref().unwrap_or(&old.strictures).clone(),
                penalties: penalties.as_ref().unwrap_or(&old.penalties).clone(),
            };
            if let Some(problem) = c.magical_group_problem(rules, &group.name, Some(*place)) {
                return Err(problem.into());
            }
            edit::check_dues(rules, c, &group)?;
            edit::set_group(c, *place, |g| *g = group);
        }
        Edit::LeaveGroup { group, .. } => {
            at(&magic::of(c)?.groups, *group, "magical group")?;
            edit::leave_group(c, *group);
        }
        Edit::TakeBackInitiation {} => {
            magic::initiation_range(rules, c)?;
            edit::take_back_initiation(c);
        }
        Edit::SetAttribute {
            attribute,
            rating,
            points,
        } => {
            let start = edit::attribute_start(rules, c, *attribute)
                .ok_or_else(|| format!("the character has no {attribute:?}"))?;
            if let Some(rating) = *rating {
                let range = edit::attribute_range(rules, c, *attribute, start);
                within("the rating", rating, range)?;
                edit::rate_attribute(rules, c, *attribute, start, rating);
            }
            if let Some(points) = *points {
                let bought = c.attributes.get(attribute).copied().unwrap_or(start);
                within("points", points, 0..=bought.saturating_sub(start))?;
                edit::set_attribute_points(rules, c, *attribute, points);
            }
        }
        Edit::SetSkillGroup { id, rating } => {
            known(rules, "skill-groups", id)?;
            within("the rating", *rating, edit::group_range(rules, c, id).1)?;
            edit::rate_group(rules, c, id, *rating);
        }
        Edit::SetSkill { .. } => set_skill(rules, c, edit)?,
        Edit::SetKnowledge { .. } => set_knowledge(rules, c, edit)?,
        Edit::RemoveKnowledge { name } => {
            let i = c.knowledge.iter().position(|k| k.name == *name);
            let i = i.ok_or_else(|| format!("no knowledge skill `{}`", name.stored()))?;
            edit::remove_knowledge(c, i);
        }
        Edit::AddContact {
            role,
            name,
            connection,
            loyalty,
            notes,
            ..
        } => {
            let new = Contact {
                role: some_role(role),
                name: name.clone(),
                connection: *connection,
                loyalty: *loyalty,
                notes: notes.clone(),
                ..Contact::default()
            };
            check_contact(rules, c, &new)?;
            c.contacts.push(new);
        }
        Edit::AddOrganization {
            organization,
            karma,
            name,
            ..
        } => {
            if organization.stored().is_empty() {
                return Err("the organization needs a name".into());
            }
            if organization.id().is_some() && *karma > 0 {
                return Err("a listed organization has its own price".into());
            }
            let new = edit::organization_contact(rules, c, organization.clone(), *karma);
            let new = new.ok_or_else(|| {
                let id = organization.stored();
                format!("`{id}` is not in organizations, or not open to the character")
            })?;
            c.contacts.push(Contact {
                name: name.clone(),
                ..new
            });
        }
        Edit::SetContact {
            contact: place,
            role,
            name,
            connection,
            loyalty,
            service,
            family,
            blackmail,
            payment,
            chips,
            notes,
        } => {
            let old = at(&c.contacts, *place, "contact")?;
            let mut new = Contact {
                role: match role {
                    Some(_) => some_role(role),
                    None => old.role.clone(),
                },
                name: name.as_ref().unwrap_or(&old.name).clone(),
                connection: connection.unwrap_or(old.connection),
                loyalty: loyalty.unwrap_or(old.loyalty),
                notes: notes.as_ref().unwrap_or(&old.notes).clone(),
                service: service.or(old.service),
                family: family.unwrap_or(old.family),
                blackmail: blackmail.unwrap_or(old.blackmail),
                payment: payment.or(old.payment),
                chips: chips.unwrap_or(old.chips),
                ..old.clone()
            };
            if chips.is_none() {
                edit::settle_chips(&mut new);
            }
            check_contact(rules, c, &new)?;
            c.contacts[*place] = new;
        }
        Edit::ImproveLoyalty { contact, surcharge } => {
            career_of(c)?;
            at(&c.contacts, *contact, "contact")?;
            edit::improve_loyalty(rules, c, *contact, *surcharge)?;
        }
        Edit::RemoveContact { contact, .. } => {
            at(&c.contacts, *contact, "contact")?;
            c.contacts.remove(*contact);
        }
        Edit::AddQuality { pick, .. } => {
            let quality = plain_quality(rules, c, pick, None)?;
            if quality.creation_only && c.career.is_some() {
                return Err(format!(
                    "quality `{}` is only to be had at creation",
                    pick.id
                ));
            }
            if qualities::clashes(c, None, pick, quality.repeatable) {
                return Err(format!("quality `{}` is listed already", pick.id));
            }
            let pick = (**pick).clone();
            qualities::add(rules, c, pick, quality.repeatable);
        }
        Edit::SetQuality {
            quality: place,
            pick,
            ..
        } => {
            let old = at(&c.qualities, *place, "quality")?;
            if old.id != pick.id {
                return Err(format!("the quality there is `{}`", old.id));
            }
            let quality = plain_quality(rules, c, pick, Some(*place))?;
            if qualities::clashes(c, Some(*place), pick, quality.repeatable) {
                return Err(format!("quality `{}` is listed like that already", pick.id));
            }
            let new = (**pick).clone();
            checked(rules, c, |c| c.qualities[*place] = new)?;
        }
        Edit::RemoveQuality { id, quality, .. } => {
            let places = c.qualities.iter().enumerate().filter(|(_, q)| q.id == *id);
            let places = places.map(|(i, _)| i);
            let places: Vec<_> = places.filter(|i| quality.is_none_or(|q| q == *i)).collect();
            match places[..] {
                [] => return Err(format!("the character has no quality `{id}` there")),
                [place] => qualities::remove(rules, c, place),
                _ => {
                    return Err(format!(
                        "quality `{id}` is there more than once: give its place as `quality`"
                    ));
                }
            }
        }
        Edit::SetWay { id, .. } => {
            let way = |id: &String| {
                rules
                    .qualities
                    .iter()
                    .any(|q| q.id == *id && q.way.is_some())
            };
            if let Some(id) = id.as_ref().filter(|id| !way(id)) {
                return Err(format!("quality `{id}` is no Way"));
            }
            edit::set_way(rules, c, id.as_deref());
        }
        Edit::SetMentor { id, .. } => {
            if let Some(id) = id {
                known(rules, "mentor-spirits", id)?;
            }
            let quality = mentor_quality(rules, c).unwrap_or(MENTOR_SPIRIT.into());
            edit::set_mentor(rules, c, &quality, id.clone());
        }
        Edit::SetMentorSide { side } => {
            let quality = mentor_quality(rules, c).ok_or("the character has no mentor")?;
            edit::set_mentor_side(rules, c, &quality, *side);
        }
        Edit::SetMentorAdvantage { advantage } => {
            magic::edit_mentor(rules, c, |q| q.advantage.clone_from(advantage))?;
        }
        Edit::SetMentorSkill { skill } => {
            magic::edit_mentor(rules, c, |q| q.skill.clone_from(skill))?;
        }
        Edit::SetDrakeOwed { karma } => magic::edit_drake(rules, c, |q, _| q.owed = *karma)?,
        Edit::SetDrakeElement { id } => magic::edit_drake(rules, c, |q, drake| {
            q.element = id.clone().filter(|id| *id != drake.element);
        })?,
        Edit::SetDrakePower { id, times } => magic::edit_drake(rules, c, |q, _| {
            edit::set_or_remove(&mut q.drake_powers, id.clone(), *times);
        })?,
        Edit::SetDrake { id } => {
            if let Some(id) = id.as_ref().filter(|id| !edit::is_dracomorphosis(rules, id)) {
                return Err(format!("quality `{id}` makes no drake"));
            }
            edit::set_dracomorphosis(rules, c, id.as_deref());
        }
        Edit::SetDrakeType { id } => {
            known(rules, "drake-types", id)?;
            let (pick, _) = c.drake(rules).ok_or("the character is no drake")?;
            let quality = pick.id.clone();
            edit::set_drake_type(rules, c, &quality, id);
        }
        Edit::AddPower { pick } => {
            magic::of(c)?;
            let power = pick.power(rules);
            let power = power.ok_or_else(|| format!("no `{}` in adept-powers", pick.id))?;
            is_listed(pick.unknown_detail(rules))?;
            let per_level = power.per_level.is_some();
            let listed = c.magic.iter().flat_map(|m| &m.powers).count();
            edit::add_power(rules, c, pick.clone(), per_level);
            if c.magic.iter().flat_map(|m| &m.powers).count() == listed {
                return Err(format!("power `{}` is listed already", pick.id));
            }
        }
        Edit::SetPower { power, level, way } => magic::set_power(rules, c, *power, *level, *way)?,
        Edit::RemovePower { power } => {
            let powers = &mut magic::of(c)?.powers;
            at(powers, *power, "power")?;
            powers.remove(*power);
        }
        Edit::SetGearKarma { karma } => {
            within("the Karma", *karma, 0..=c.gear_karma_max(rules))?;
            c.gear_karma = *karma;
        }
        Edit::BuyGear { pick, into, .. } => buy_gear(rules, c, pick, into)?,
        Edit::SetFocusPower { place, power, .. } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(holds_power) {
                return Err("the item holds no power".into());
            }
            known(rules, "adept-powers", &power.id)?;
            is_listed(power.unknown_detail(rules))?;
            gear::edit_at(c, place, |p| gear::set_power(rules, p, power.clone()));
        }
        Edit::SetGearRating { place, rating, .. } => {
            let pick = gear_at(c, place)?;
            if pick.factory {
                return Err("its rating is the one it is sold with".into());
            }
            let gear = pick.gear(rules);
            if gear.is_some_and(holds_power) {
                return Err("its Force follows from its power, use set-focus-power".into());
            }
            let [min, max] = gear
                .and_then(|g| g.ratings)
                .ok_or("the item has no rating")?;
            within("the rating", *rating, min..=max)?;
            gear::edit_at(c, place, |p| gear::set_rating(rules, p, *rating));
        }
        Edit::SetGearQuantity {
            place, quantity, ..
        } => {
            gear_details::set_quantity(rules, c, place, *quantity)?;
        }
        Edit::SetGearPrice { place, price } => gear_details::set_price(rules, c, place, *price)?,
        Edit::SetGrade { place, grade, .. } => {
            gear_at(c, place)?;
            checked(rules, c, |c| gear::edit_at(c, place, |p| p.grade = *grade))?;
        }
        Edit::SetGearPurpose { .. } => gear_details::set_purpose(rules, c, edit)?,
        Edit::CustomizeLimb {
            place,
            strength,
            agility,
            side,
            ..
        } => {
            let gear = gear_at(c, place)?.gear(rules);
            let limb = gear.and_then(|g| g.limb);
            let limb = limb.ok_or("the item is no cyberlimb")?;
            if let Some(side) = *side {
                if !limb.place.is_sided() {
                    return Err("only arms and legs have a side".into());
                }
                if !c.sides(rules, limb.place).contains(&side) {
                    let place = limb.place.name();
                    return Err(format!("the character has no {} {place}", side.name()));
                }
                gear::set_side(rules, c, place[0], side);
            }
            for (attribute, value) in [
                (Attribute::Strength, strength),
                (Attribute::Agility, agility),
            ] {
                if let Some(value) = *value {
                    let range = gear::limb_range(rules, c, attribute);
                    within(&format!("{attribute:?}"), value, range)?;
                    gear::edit_at(c, place, |p| gear::customize_limb(p, attribute, value));
                }
            }
        }
        Edit::SetMainHand { side } => {
            if !c.sides(rules, LimbPlace::Arm).contains(side) {
                return Err(format!("the character has no {} arm", side.name()));
            }
            edit::set_main_hand(rules, c, *side);
        }
        Edit::SetWeaponHand { place, hand } => {
            let gear = gear_at(c, place)?.gear(rules);
            let host = host_of(c, place).and_then(|p| p.gear(rules));
            if !gear.is_some_and(|g| c.grips(rules, g, host).contains(hand)) {
                return Err("the item can't be held like that".into());
            }
            gear::set_hand(rules, c, place, *hand);
        }
        Edit::LoadWeapon { place, ammo, way } => {
            let gear = gear_at(c, place)?.gear(rules);
            let ways = gear.map_or(&[][..], |g| &g.weapons);
            let ammo = ammo.map(|i| gear_at(c, &vec![i])).transpose()?;
            let ammo = ammo.map(|a| Loaded::with(rules, a));
            let fits = |w: &Weapon| match &ammo {
                Some(ammo) => ammo.fits(rules, w),
                None => w.fires.is_some(),
            };
            let wanted = (0..ways.len()).filter(|i| way.is_none_or(|way| way == *i));
            let ways: Vec<_> = wanted.filter(|i| fits(&ways[*i])).collect();
            if ways.is_empty() {
                return Err("the item does not fire that".into());
            }
            for way in ways {
                gear::set_loaded(rules, c, place, way, ammo.clone());
            }
        }
        Edit::SwitchGear { place, on } => {
            let pick = gear_at(c, place)?;
            if let Some(why) = gear::stopped_by(rules, c, place).filter(|_| *on) {
                return Err(format!("gear `{}`: {why}", pick.id));
            }
            gear::switch(rules, c, place, *on);
        }
        Edit::BurnSin { place, on } => {
            if !gear_at(c, place)?.is_fake_sin() {
                return Err("the item is no fake SIN".into());
            }
            gear::edit_at(c, place, |p| p.burned = *on);
        }
        Edit::TakeDrug { place, taken } => {
            if gear_at(c, place)?.drug(rules).is_none() {
                return Err("the item is no drug".into());
            }
            gear::set_taken(c, place, *taken);
        }
        Edit::SwitchWifi { place, on } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(|g| g.has_wifi_switch()) {
                return Err("the item has no WiFi to switch".into());
            }
            gear::switch_wifi(rules, c, place, *on);
        }
        Edit::SlaveGear { item, on } => {
            let pick = gear_at(c, &vec![*item])?;
            if !pick.is_device(rules) {
                return Err("the item is no device".into());
            }
            if *on && c.possible_master(rules, pick).is_none() {
                return Err("the character has no other device it can be a slave of".into());
            }
            if let Some(why) = gear::slaving_stopped_by(rules, c, *item).filter(|_| *on) {
                return Err(why);
            }
            c.gear[*item].slaved = *on;
        }
        Edit::UseConsole { console } => {
            let gear = gear_at(c, &vec![*console])?.gear(rules);
            if !gear.is_some_and(Gear::is_console) {
                return Err("the item is no rigger console".into());
            }
            gear::use_console(c, *console);
        }
        Edit::RunPersona { place } => {
            if let Some(place) = place {
                let gear = gear_at(c, place)?.gear(rules);
                if !gear.is_some_and(Gear::runs_persona) {
                    return Err("no persona runs on the item".into());
                }
            }
            gear::run_persona(c, place.as_ref());
        }
        Edit::ArrangeDeck {
            place,
            attribute,
            step,
        } => {
            let gear = gear_at(c, place)?.gear(rules);
            let array = gear.and_then(|g| g.attribute_array);
            let array = array.ok_or("the item is no cyberdeck")?;
            if *step >= array.len() {
                return Err(format!("`step` goes from 0 to {}", array.len() - 1));
            }
            gear::arrange(c, place, *attribute, *step);
        }
        Edit::OverclockDeck { place, attribute } => {
            if !gear::can_overclock(rules, c, gear_at(c, place)?) {
                return Err("only an Overclocker can, and only a cyberdeck".into());
            }
            gear::overclock(c, place, *attribute);
        }
        Edit::NameGear { place, detail } => {
            let pick = gear_at(c, place)?;
            let exotic = pick.gear(rules).and_then(|g| g.exotic_skill(rules));
            if let Some(skill) = exotic {
                if !c
                    .skill_details(rules, skill)
                    .contains(&Some(detail.clone()))
                {
                    return Err(format!("the character has no `{}` for that", skill.id));
                }
            } else if !pick.names_detail(rules) {
                return Err("the item takes no detail".into());
            }
            if detail.stored().trim().is_empty() {
                return Err("the detail is empty".into());
            }
            gear::edit_at(c, place, |p| p.detail = Some(detail.clone()));
            is_listed(gear_at(c, place)?.unknown_detail(rules))?;
        }
        Edit::ModifyWeapon {
            place,
            modifications,
        } => {
            gear_at(c, place)?;
            let stopped = gear::modifications_stopped_by(rules, c, place, modifications);
            if let Some(why) = stopped.filter(|_| !modifications.is_empty()) {
                return Err(why);
            }
            gear::set_modifications(c, place, modifications.clone());
        }
        Edit::BondFocus { place, on, .. } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(Gear::is_focus) {
                return Err("the item is no focus".into());
            }
            gear::edit_at(c, place, |p| p.bonded = *on);
        }
        Edit::RemoveGear { place, .. } => {
            if gear_at(c, place)?.factory {
                return Err("it is sold with what it is in, or comes with a quality".into());
            }
            gear::remove(c, place);
        }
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

/// Own text that is empty stands for none.
fn some_role(role: &Option<Picked>) -> Option<Picked> {
    role.clone().filter(|role| !role.stored().is_empty())
}

fn check_contact(rules: &Rules, c: &Character, contact: &Contact) -> Result<(), String> {
    if let Some(id) = contact.role.as_ref().and_then(Picked::id) {
        known(rules, "contact-roles", id)?;
    }
    if contact.organization.is_some()
        && (contact.role.is_some() || contact.family || contact.blackmail)
    {
        return Err("an organization has no role, and is neither family nor blackmailed".into());
    }
    if let Some(service) = contact.service
        && !edit::contact_services(contact).contains(&service)
    {
        return Err("an organization only helps with legwork and networking".into());
    }
    if contact.chips != 0 && !edit::has_chips(c, contact) {
        return Err("chips are for play, without organizations and those blackmailed".into());
    }
    let [connections, loyalties] = edit::contact_ranges(rules, c, contact);
    within("connection", contact.connection, connections)?;
    within("loyalty", contact.loyalty, loyalties)
}

fn set_skill(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    let Edit::SetSkill {
        id,
        detail,
        rating,
        points,
        specializations,
        custom_specializations,
        specialization_points,
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    let skill = rules.skills.iter().find(|s| s.id == *id);
    let skill = skill.ok_or_else(|| format!("no `{id}` in skills"))?;
    let detail = detail.as_ref();
    match (skill.specific, detail) {
        (true, None) => return Err(format!("skill `{id}` needs a detail")),
        (false, Some(_)) => return Err(format!("skill `{id}` takes no detail")),
        _ => {}
    }
    is_listed(unknown_detail(&rules.exotic_uses(id), detail))?;
    let mut ids = specializations.iter().flatten();
    if let Some(id) = ids.find(|id| !skill.specializations.contains(id)) {
        return Err(format!("no specialization `{id}` in skill `{}`", skill.id));
    }
    let floor = edit::skill_floor(rules, c, skill);
    if let Some(rating) = *rating {
        let range = edit::skill_range(rules, c, skill, detail);
        within("the rating", rating, range)?;
    }
    edit::edit_skill(rules, c, id, detail, floor, |p| {
        p.rating = rating.unwrap_or(p.rating);
        if let Some(ids) = specializations {
            p.specializations.clone_from(ids);
        }
        if let Some(names) = custom_specializations {
            p.custom_specializations.clone_from(names);
        }
    });
    // After the ranks, which take points by themselves.
    if let Some(points) = *points {
        let ranks = c.skill_rating(rules, id, detail).saturating_sub(floor);
        within("points", points, 0..=ranks)?;
        edit::edit_skill(rules, c, id, detail, floor, |p| p.points = points);
    }
    if let Some(points) = *specialization_points {
        let mut picks = c.skills.iter();
        let pick = picks.find(|p| p.id == *id && p.detail.as_ref() == detail);
        let count = pick.map_or(0, SkillPick::specialization_count);
        within("specialization points", points, 0..=count as u8)?;
        edit::edit_skill(rules, c, id, detail, floor, |p| {
            p.specialization_points = points
        });
    }
    Ok(())
}

fn set_knowledge(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    let Edit::SetKnowledge {
        name,
        new_name,
        kind,
        rating,
        points,
        native,
        needs_reading,
        specializations,
        custom_specializations,
        specialization_points,
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    for id in [Some(name), new_name.as_ref()].into_iter().flatten() {
        id.id()
            .map_or(Ok(()), |id| known(rules, "knowledge-skills", id))?;
    }
    let i = match c.knowledge.iter().position(|k| k.name == *name) {
        Some(i) => i,
        None => {
            let listed = || Some(rules.knowledge_skill(name.id()?)?.kind);
            let kind = kind.or_else(listed);
            let kind = kind.ok_or("a new knowledge skill needs a kind")?;
            edit::add_named_knowledge(rules, c, name.clone(), kind);
            c.knowledge.len() - 1
        }
    };
    if let Some(rating) = *rating {
        let range = edit::knowledge_range(rules, c, &c.knowledge[i]);
        within("the rating", rating, range)?;
    }
    if needs_reading.is_some() && !edit::can_need_reading(rules, c, &c.knowledge[i]) {
        return Err("`needs-reading` is for illiterate characters in play".into());
    }
    edit::edit_knowledge(rules, c, i, |k| {
        k.kind = kind.unwrap_or(k.kind);
        k.native = native.unwrap_or(k.native);
        k.needs_reading = needs_reading.unwrap_or(k.needs_reading);
        k.rating = rating.or(k.rating);
        if let Some(ids) = specializations {
            k.specializations.clone_from(ids);
        }
        if let Some(names) = custom_specializations {
            k.custom_specializations.clone_from(names);
        }
    });
    // After the ranks, which take points by themselves.
    if let Some(points) = *points {
        within("points", points, 0..=c.knowledge[i].rating.unwrap_or(0))?;
        edit::edit_knowledge(rules, c, i, |k| k.points = points);
    }
    if let Some(points) = *specialization_points {
        let count = c.knowledge[i].specialization_count();
        within("specialization points", points, 0..=count as u8)?;
        edit::edit_knowledge(rules, c, i, |k| k.specialization_points = points);
    }
    if let Some(new_name) = new_name {
        edit::rename_knowledge(c, i, new_name.clone());
    }
    // Also those it had before it became another skill.
    let k = &c.knowledge[i];
    let skill = k.name.id().unwrap_or_default();
    let mut ids = k.specializations.iter();
    if let Some(id) = ids.find(|id| listed_specialization(rules, skill, id).is_none()) {
        return Err(format!(
            "no specialization `{id}` to choose for that skill: one that isn't listed, or that \
             an open one asks for, goes in `custom-specializations`"
        ));
    }
    Ok(())
}

/// The quality that has the mentor.
fn mentor_quality(rules: &Rules, c: &Character) -> Option<String> {
    let mut picks = c.qualities.iter();
    let pick = picks.find(|q| edit::mentor_kind(rules, q).is_some());
    pick.map(|q| q.id.clone())
}

/// The pick's quality, unless it has edits of its own; `place` is where it is listed.
fn plain_quality<'a>(
    rules: &'a Rules,
    c: &Character,
    pick: &QualityPick,
    place: Option<usize>,
) -> Result<&'a Quality, String> {
    let id = &pick.id;
    let quality = rules.qualities.iter().find(|q| q.id == *id);
    let quality = quality.ok_or_else(|| format!("no `{id}` in qualities"))?;
    is_listed(pick.unknown_detail(rules))?;
    let own_edit = if is_way(rules, pick) {
        Some("set-way")
    } else if quality.mentor.is_some() {
        Some("set-mentor")
    } else if edit::is_dracomorphosis(rules, id) {
        Some("set-drake")
    } else {
        None
    };
    if let Some(edit) = own_edit {
        return Err(format!("use {edit} for quality `{id}`"));
    }
    if pick.lacks_detail(quality) {
        let what = choice_name(rules, "qualities", id, "detail");
        return Err(format!("quality `{id}` needs a `detail`: {what}"));
    }
    let mut chosen = quality.chosen_options(&pick.parts);
    if let Some(option) = chosen.find(|o| !o.allowed(&c.rules)) {
        let part = &option.id;
        return Err(format!(
            "quality `{id}`, `{part}`: not in the allowed books"
        ));
    }
    if let Some(problem) = c.choices_problem(rules, pick, place) {
        return Err(format!("quality `{id}`, `choices`: {problem}"));
    }
    Ok(quality)
}

fn gear_at<'a>(c: &'a Character, place: &gear::Place) -> Result<&'a GearPick, String> {
    gear::pick_at(&c.gear, place).ok_or_else(|| format!("no gear at {place:?}"))
}

/// The item that the one at `place` is a part of.
fn host_of<'a>(c: &'a Character, place: &gear::Place) -> Option<&'a GearPick> {
    let (_, host) = place.split_last()?;
    gear::pick_at(&c.gear, host)
}

fn buy_gear(
    rules: &Rules,
    c: &mut Character,
    pick: &GearPick,
    into: &gear::Place,
) -> Result<(), String> {
    let gear = pick.gear(rules);
    let gear = gear.ok_or_else(|| format!("no `{}` in gear", pick.id))?;
    is_listed(pick.unknown_detail(rules))?;
    if pick.side.is_none() && gear.limb.is_some_and(|l| l.place.is_sided()) {
        return Err(format!("gear `{}` needs a side", pick.id));
    }
    if pick.class.is_none() && !gear.classes.is_empty() {
        return Err(format!("gear `{}` needs a class", pick.id));
    }
    let host = gear::pick_at(&c.gear, into).and_then(|p| p.gear(rules));
    let missing = match gear.choice {
        _ if pick.model.is_none() && gear::asks_model(gear, host) => Some("a `model`"),
        Some(GearChoice::SpellCategory) if pick.spells.is_none() => Some("`spells`"),
        Some(GearChoice::Spirit) if pick.spirit.is_none() => Some("a `spirit`"),
        Some(GearChoice::Power) if pick.power.is_none() => Some("a `power`"),
        _ => None,
    };
    if let Some(missing) = missing {
        return Err(format!("gear `{}` needs {missing}", pick.id));
    }
    let mut pick = pick.clone();
    if let Some(host) = gear::pick_at(&c.gear, into)
        && pick.model.is_none()
    {
        pick.model = gear::new_part(rules, gear, host).model;
    }
    if let Some(model) = &pick.model {
        let model = rules.gear.iter().find(|g| g.id == *model);
        if !model.is_some_and(|m| gear.allows_model(m)) {
            return Err(format!("gear `{}` is not made for that `model`", pick.id));
        }
    }
    if let Some(power) = pick.power.clone().filter(|_| holds_power(gear)) {
        known(rules, "adept-powers", &power.id)?;
        gear::set_power(rules, &mut pick, power);
    }
    let misfit = if into.is_empty() {
        gear::barred(rules, c, &pick)
    } else {
        gear_at(c, into)?;
        gear::misfit(rules, c, into, gear, pick.rating)
    };
    if let Some(misfit) = misfit {
        return Err(format!("gear `{}`: {misfit}", pick.id));
    }
    gear::buy(rules, c, into, pick);
    Ok(())
}

fn holds_power(gear: &Gear) -> bool {
    gear.choice == Some(GearChoice::Power)
}
