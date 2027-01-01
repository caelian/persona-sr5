use super::*;

#[test]
fn access_follows_the_saved_settings() {
    let [on, off, renewed] = [(true, "a"), (false, "a"), (true, "b")].map(|(on, token)| {
        let token = token.into();
        AgentAccess { on, token }
    });
    let saved = |agents: &AgentAccess| {
        let agents = agents.clone();
        Ok(Some(Settings {
            agents,
            ..Settings::default()
        }))
    };
    assert_eq!(changed_elsewhere(saved(&on), &on), None);
    assert_eq!(changed_elsewhere(saved(&off), &on), Some(off));
    assert_eq!(changed_elsewhere(saved(&renewed), &on), Some(renewed));
    // Nothing is known then.
    assert_eq!(changed_elsewhere(Ok(None), &on), None);
    assert_eq!(changed_elsewhere(Err("broken".into()), &on), None);
}
