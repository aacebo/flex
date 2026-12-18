use ms_compose::{Merge, Resource};

#[test]
fn merges_yaml_values_recursively() {
    let mut base: serde_yaml::Value =
        serde_yaml::from_str("map: {left: 1, shared: old}\nitems: [one]\nreplace: {old: true}\n").unwrap();
    let other: serde_yaml::Value = serde_yaml::from_str("map: {right: 2, shared: new}\nitems: [two]\nreplace: null\n").unwrap();
    base.merge(other).unwrap();

    assert_eq!(base["map"]["left"].as_i64(), Some(1));
    assert_eq!(base["map"]["right"].as_i64(), Some(2));
    assert_eq!(base["map"]["shared"].as_str(), Some("new"));
    assert_eq!(base["items"].as_sequence().unwrap().len(), 2);
    assert!(base["replace"].is_null());
}

#[test]
fn merges_extra_values_for_each_resource() {
    let inputs = [
        ("entra/agent-identity", "blueprint: 550e8400-e29b-41d4-a716-446655440000\n"),
        ("entra/agent-identity-blueprint", ""),
        (
            "entra/agent-user",
            "identity: 550e8400-e29b-41d4-a716-446655440000\nprincipal: agent@example.com\n",
        ),
        ("entra/application", ""),
        ("a365/agent-registration", ""),
        (
            "a365/messaging-endpoint",
            "blueprint: 550e8400-e29b-41d4-a716-446655440000\nurl: /messages\n",
        ),
        ("teams/application", "manifest: app.json\n"),
        ("teams/bot", "identity: 550e8400-e29b-41d4-a716-446655440000\n"),
    ];

    for (tag, fields) in inputs {
        let mut base: Resource =
            serde_yaml::from_str(&format!("type: {tag}\n{fields}custom: {{left: 1, items: [one]}}\n")).unwrap();
        let other: Resource =
            serde_yaml::from_str(&format!("type: {tag}\n{fields}custom: {{right: 2, items: [two]}}\n")).unwrap();
        base.merge(other).unwrap();

        let value = serde_yaml::to_value(base).unwrap();
        assert_eq!(value["custom"]["left"].as_i64(), Some(1));
        assert_eq!(value["custom"]["right"].as_i64(), Some(2));
        assert_eq!(value["custom"]["items"].as_sequence().unwrap().len(), 2);
    }
}

#[test]
fn merges_optional_registration_values() {
    let mut base: Resource = serde_yaml::from_str("type: a365/agent-registration\ncard: {left: 1}\n").unwrap();
    let other: Resource =
        serde_yaml::from_str("type: a365/agent-registration\ncard: {right: 2}\nauthorization: {type: oauth}\n").unwrap();
    base.merge(other).unwrap();
    let value = serde_yaml::to_value(base).unwrap();
    assert_eq!(value["card"]["left"].as_i64(), Some(1));
    assert_eq!(value["card"]["right"].as_i64(), Some(2));
    assert_eq!(value["authorization"]["type"].as_str(), Some("oauth"));
}
