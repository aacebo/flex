use ms_compose::{Compile, Project, Resource};

fn scope() -> std::sync::Arc<ms_compose::Scope> {
    let project: Project = serde_yaml::from_str("name: example\nversion: 550e8400-e29b-41d4-a716-446655440000\n").unwrap();
    project.scope()
}

#[test]
fn renders_string_fields_for_each_resource() {
    let inputs = [
        (
            "type: entra/agent-identity\nblueprint: '{{ version }}'\nowners: ['{{ name }}']\nsponsors: ['{{ name }}']\n",
            "owners",
            "example",
        ),
        (
            "type: entra/agent-identity-blueprint\ndescription: '{{ name }}'\n",
            "description",
            "example",
        ),
        (
            "type: entra/agent-user\nidentity: '{{ version }}'\nprincipal: '{{ name }}@example.com'\ntitle: '{{ name }}'\n",
            "title",
            "example",
        ),
        ("type: entra/application\naudience: '{{ name }}'\n", "audience", "example"),
        (
            "type: a365/agent-registration\nsource_id: '{{ name }}'\n",
            "source_id",
            "example",
        ),
        (
            "type: a365/messaging-endpoint\nblueprint: '{{ version }}'\nurl: 'https://{{ name }}.com'\n",
            "url",
            "https://example.com",
        ),
        (
            "type: teams/application\nmanifest: '{{ name }}.json'\ndescription: '{{ name }}'\n",
            "description",
            "example",
        ),
        (
            "type: teams/bot\nidentity: '{{ version }}'\nendpoint: 'https://{{ name }}.com'\n",
            "endpoint",
            "https://example.com",
        ),
    ];

    for (input, field, expected) in inputs {
        let input = format!("{input}custom:\n  nested: ['{{{{ name }}}}', 42, true]\n");
        let resource: Resource = serde_yaml::from_str(&input).unwrap();
        let value = serde_yaml::to_value(resource.compile(scope()).unwrap()).unwrap();
        let actual = if field == "owners" { &value[field][0] } else { &value[field] };
        assert_eq!(actual.as_str(), Some(expected));
        assert_eq!(value["custom"]["nested"][0].as_str(), Some("example"));
        assert_eq!(value["custom"]["nested"][1].as_i64(), Some(42));
        assert_eq!(value["custom"]["nested"][2].as_bool(), Some(true));
    }
}

#[test]
fn renders_maps_permissions_and_registration_values() {
    let resource: Resource = serde_yaml::from_str(
        "type: entra/agent-identity-blueprint\ntags:\n  '{{ name }}': '{{ name }}-tag'\npermissions:\n  '{{ name }}':\n    delegated: ['{{ name }}.Read']\n    application: ['{{ name }}.Write']\n",
    )
    .unwrap();
    let value = serde_yaml::to_value(resource.compile(scope()).unwrap()).unwrap();
    assert_eq!(value["tags"]["example"].as_str(), Some("example-tag"));
    assert_eq!(value["permissions"]["example"]["delegated"][0].as_str(), Some("example.Read"));
    assert_eq!(
        value["permissions"]["example"]["application"][0].as_str(),
        Some("example.Write")
    );

    let resource: Resource = serde_yaml::from_str(
        "type: a365/agent-registration\nowners: ['{{ name }}']\ncard:\n  '{{ name }}': ['{{ name }}']\nauthorization:\n  reference: '{{ name }}'\n",
    )
    .unwrap();
    let value = serde_yaml::to_value(resource.compile(scope()).unwrap()).unwrap();
    assert_eq!(value["owners"][0].as_str(), Some("example"));
    assert_eq!(value["card"]["example"][0].as_str(), Some("example"));
    assert_eq!(value["authorization"]["reference"].as_str(), Some("example"));
}

#[test]
fn returns_template_errors_from_nested_values() {
    let resource: Resource = serde_yaml::from_str("type: a365/agent-registration\ncard:\n  value: '{{'\n").unwrap();
    assert!(resource.compile(scope()).is_err());
}
