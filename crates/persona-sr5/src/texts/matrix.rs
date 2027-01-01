use persona_sr5_core::character::VirtualReality;
use persona_sr5_core::rules::Test;
use persona_sr5_core::tr;

/// What is missing for virtual reality.
pub(crate) fn vr_lacks(vr: &VirtualReality) -> Vec<&'static str> {
    let interface = vr
        .lacks_neural_interface
        .then(|| tr!("VR needs a direct neural interface: trodes, a datajack or an implant."));
    let module = vr.lacks_sim_module.then(|| {
        tr!("VR needs a sim module: in the device the persona runs on, or a control rig.")
    });
    [interface, module].into_iter().flatten().collect()
}

/// The tests against what others do to the persona.
pub(crate) fn defense_tests() -> [(&'static str, Test); 3] {
    [
        (tr!("Resist Matrix damage"), Test::MatrixDamage),
        (tr!("Resist biofeedback damage"), Test::BiofeedbackDamage),
        (tr!("Defend against Trace Icon"), Test::TraceDefense),
    ]
}
