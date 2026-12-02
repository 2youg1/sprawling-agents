// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::unwrap_used, clippy::panic, reason = "test code")]

use kernel::config::{SearchConfiguration, SearchSupplier};
use kernel::{Address, IdemKey, RunId, Seq};

use crate::worker::*;

#[test]
fn a_refused_connector_reference_leaves_the_whole_building_selection_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = opened(dir.path());
    let lab = Address::parse("lab").unwrap();
    city::create_building(dir.path(), &lab, city::BuildingTemplate::Minimal).unwrap();
    let file = kernel::layout::CityLayout::new(dir.path()).config(&lab);
    city::write_catalog(
        dir.path(),
        &lab,
        &kernel::config::ExposureTable {
            tools: [("exec".to_owned(), kernel::config::Exposure::Core)].into(),
            namespaces: std::collections::BTreeMap::new(),
            skills: std::collections::BTreeMap::new(),
        },
    )
    .unwrap();
    let before = std::fs::read(&file).unwrap();
    let settings = wire::BuildingSettings {
        addr: lab,
        sandbox: None,
        mcp: None,
        desktop: None,
        context_second_threshold: None,
        catalog: Some(kernel::config::ExposureTable {
            tools: [("exec".to_owned(), kernel::config::Exposure::Off)].into(),
            namespaces: std::collections::BTreeMap::new(),
            skills: std::collections::BTreeMap::new(),
        }),
        mcp_references: Some(vec![kernel::McpReference::legacy(
            kernel::ServerLabel::parse("absent").unwrap(),
        )]),
        skill_pins: None,
        reading_room: None,
        idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, b"invalid-reference"),
    };

    let refused = worker
        .handle(wire::Command::ConfigureBuilding(settings))
        .unwrap_err();

    assert_eq!(refused.code(), &kernel::AxCode::ConfigInvalid);
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[test]
fn a_refused_mcp_definition_cannot_write_the_sandbox_from_the_same_frame() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut worker = opened(root);
    let lab = Address::parse("lab").unwrap();
    city::create_building(root, &lab, city::BuildingTemplate::Minimal).unwrap();
    let file = city::config_path(root, &lab, city::Layer::Building).unwrap();
    let original = b"# The existing building configuration\n[clock]\nstamp = \"hour\"\n";
    std::fs::write(&file, original).unwrap();
    let rules_file = city::rules_path(root, &lab);
    let original_rules = std::fs::read(&rules_file).unwrap();
    let limits = kernel::SandboxLimits {
        shell: true,
        ..kernel::SandboxLimits::default()
    };
    let command = |url: &str, mcp_references, key: &[u8]| {
        wire::Command::ConfigureBuilding(wire::BuildingSettings {
            addr: lab.clone(),
            sandbox: Some(limits.clone()),
            mcp: Some(vec![kernel::McpServer {
                label: kernel::ServerLabel::parse("docs").unwrap(),
                transport: kernel::McpTransport::Http {
                    url: url.to_owned(),
                    headers: Vec::new(),
                },
            }]),
            desktop: None,
            context_second_threshold: None,
            catalog: None,
            mcp_references,
            skill_pins: None,
            reading_room: Some(vec!["review".to_owned()]),
            idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, key),
        })
    };

    let position = worker.ledger.position();
    let refused = worker
        .handle(command("not-a-url", None, b"refused"))
        .unwrap_err();
    assert_eq!(refused.code(), &kernel::AxCode::ConfigInvalid);
    assert_eq!(std::fs::read(&file).unwrap(), original);
    assert_eq!(std::fs::read(&rules_file).unwrap(), original_rules);
    assert_eq!(worker.ledger.position(), position);

    let reference = kernel::McpReference::legacy(kernel::ServerLabel::parse("docs").unwrap());
    worker
        .handle(command(
            "https://docs.example/mcp",
            Some(vec![reference.clone()]),
            b"fixed",
        ))
        .unwrap();
    let config = city::own_layer(root, &lab).unwrap();
    assert_eq!(config.sandbox(), Some(&limits));
    assert_eq!(
        config.clock_stamp(),
        Some(kernel::ClockStampGranularity::Hour)
    );
    assert_eq!(config.mcp().unwrap().definitions.as_ref().unwrap().len(), 1);
    assert_eq!(
        config.mcp().unwrap().references.as_deref(),
        Some(&[reference][..])
    );
    let rules = city::load(root, &lab).unwrap();
    assert_eq!(rules.reading_room(), ["review"]);
    assert!(worker.ledger.position() > position);
}

#[test]
fn removing_a_definition_preserves_its_reference_until_a_valid_selection_is_saved() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut worker = opened(root);
    let lab = Address::parse("lab").unwrap();
    city::create_building(root, &lab, city::BuildingTemplate::Minimal).unwrap();
    let file = city::config_path(root, &lab, city::Layer::Building).unwrap();
    let original = b"[[mcp]]\nlabel = \"docs\"\nurl = \"https://docs.example/mcp\"\n\n[[mcp_ref]]\nlabel = \"docs\"\n";
    std::fs::write(&file, original).unwrap();
    let selected = city::load_config(root, &lab).unwrap();
    let command = |mcp_references, key: &[u8]| {
        wire::Command::ConfigureBuilding(wire::BuildingSettings {
            addr: lab.clone(),
            sandbox: None,
            mcp: Some(Vec::new()),
            desktop: None,
            context_second_threshold: None,
            catalog: None,
            mcp_references,
            skill_pins: None,
            reading_room: None,
            idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, key),
        })
    };

    let position = worker.ledger.position();
    let refused = worker.handle(command(None, b"dangling")).unwrap_err();
    assert_eq!(refused.code(), &kernel::AxCode::ConfigInvalid);
    assert_eq!(refused.action(), "write a configuration layer");
    assert!(refused.subject().starts_with(&file.display().to_string()));
    assert!(refused.subject().contains("docs"));
    assert!(refused.recovery().contains("remove its reference"));
    assert_eq!(std::fs::read(&file).unwrap(), original);
    assert_eq!(worker.ledger.position(), position);

    worker.handle(command(Some(Vec::new()), b"clear")).unwrap();
    assert!(
        city::load_config(root, &lab)
            .unwrap()
            .mcp_references
            .is_empty()
    );

    std::fs::write(&file, original).unwrap();
    city::write_mcp(root, &lab, city::Layer::City, &selected.mcp).unwrap();
    worker.handle(command(None, b"inherit")).unwrap();
    let inherited = city::load_config(root, &lab).unwrap();
    assert_eq!(inherited.mcp_references, selected.mcp_references);
    assert_eq!(inherited.mcp, selected.mcp);
}

#[test]
fn an_unrelated_building_edit_can_leave_a_hand_written_reference_for_later_repair() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut worker = opened(root);
    let lab = Address::parse("lab").unwrap();
    city::create_building(root, &lab, city::BuildingTemplate::Minimal).unwrap();
    let file = city::config_path(root, &lab, city::Layer::Building).unwrap();
    std::fs::write(&file, b"[[mcp_ref]]\nlabel = \"absent\"\n").unwrap();
    let limits = kernel::SandboxLimits {
        shell: true,
        ..kernel::SandboxLimits::default()
    };
    worker
        .handle(wire::Command::ConfigureBuilding(wire::BuildingSettings {
            addr: lab.clone(),
            sandbox: Some(limits.clone()),
            mcp: None,
            desktop: None,
            context_second_threshold: None,
            catalog: None,
            mcp_references: None,
            skill_pins: None,
            reading_room: None,
            idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, b"unrelated-sandbox"),
        }))
        .unwrap();
    let layer = city::own_layer(root, &lab).unwrap();
    assert_eq!(layer.sandbox(), Some(&limits));
    let reference = kernel::McpReference::legacy(kernel::ServerLabel::parse("absent").unwrap());
    assert_eq!(
        layer.mcp().unwrap().references.as_deref(),
        Some(&[reference][..])
    );
}

fn opened(root: &std::path::Path) -> RunWorker {
    crate::worker::fixture::init_city(root).unwrap();
    RunWorker::new(
        root,
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap()
}

fn custom(selected: &str) -> SearchConfiguration {
    SearchConfiguration::Custom {
        selected: kernel::ServerLabel::parse(selected).unwrap(),
        suppliers: vec![SearchSupplier {
            id: kernel::ServerLabel::parse("brave").unwrap(),
            url: "https://search.example/mcp".to_owned(),
            remote: "brave_web_search".to_owned(),
            query_field: "query".to_owned(),
            objective_field: None,
            count_field: Some("count".to_owned()),
            accounts: vec![kernel::event::record::ProviderAccount {
                id: kernel::ServerLabel::parse("main").unwrap(),
                reference: Some(kernel::SecretRef::new("search", "brave.main").unwrap()),
                header: Some("x-api-key".to_owned()),
            }],
        }],
    }
}

fn configure(search: SearchConfiguration, tag: &[u8]) -> wire::Command {
    wire::Command::ConfigureCity(wire::CitySettings {
        keep_warm: Some(kernel::KeepWarm::FiveMinute),
        effort: None,
        search: Some(search),
        catalog: None,
        skill_shelves: None,
        idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, tag),
    })
}

#[test]
fn a_city_search_setting_lands_in_the_city_layer_and_reads_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = opened(dir.path());

    worker
        .handle(configure(custom("brave"), b"custom"))
        .unwrap();
    let wire::Answer::Config(answer) = crate::views::ask(
        dir.path(),
        &wire::Query::Config {
            addr: Address::parse("lab/room1").unwrap(),
        },
    )
    .unwrap() else {
        panic!("the configuration ladder is answered");
    };

    assert_eq!(
        answer.search,
        wire::SettledSearch {
            configuration: custom("brave"),
            from: wire::ConfigLayer::City,
            city: Some(custom("brave")),
            default_url: city::default_search_supplier().unwrap().url,
            account_status: vec![wire::SupplierAccounts {
                supplier: kernel::ServerLabel::parse("brave").unwrap(),
                accounts: vec![wire::AccountStatus {
                    id: kernel::ServerLabel::parse("main").unwrap(),
                    key: wire::KeyState::Unread,
                }],
            }],
        }
    );
}

#[test]
fn a_local_skill_library_is_mounted_and_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let library = tempfile::tempdir().unwrap();
    let mut worker = opened(dir.path());
    let lab = Address::parse("lab").unwrap();
    city::create_building(dir.path(), &lab, city::BuildingTemplate::Minimal).unwrap();
    std::fs::create_dir_all(library.path().join("review")).unwrap();
    std::fs::write(
        library.path().join("review/SKILL.md"),
        "# Review a change\n\nRead the evidence first.\n",
    )
    .unwrap();
    let path = library.path().to_string_lossy().into_owned();

    worker
        .handle(wire::Command::ConfigureCity(wire::CitySettings {
            keep_warm: None,
            effort: None,
            search: None,
            catalog: None,
            skill_shelves: Some(vec![path.clone()]),
            idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, b"skill-library"),
        }))
        .unwrap();
    let wire::Answer::Skills(answer) = crate::views::ask(
        dir.path(),
        &wire::Query::Skills {
            building: lab.clone(),
        },
    )
    .unwrap() else {
        panic!("the skills shelf is answered");
    };

    assert_eq!(answer.external_shelves, vec![path.clone()]);
    assert!(answer.skills.iter().any(|skill| {
        skill.name == "review"
            && skill.shelf
                == (wire::SkillShelf::External {
                    index: 0,
                    path: "review/SKILL.md".to_owned(),
                })
    }));
    assert_eq!(
        city::city_shelves(dir.path(), library.path().parent().unwrap()).unwrap(),
        vec![library.path().to_path_buf()]
    );
}

#[test]
fn a_refused_skill_shelf_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = opened(dir.path());
    let file = kernel::layout::CityLayout::new(dir.path()).city_config();
    let before = std::fs::read(&file).ok();

    let refused = worker
        .handle(wire::Command::ConfigureCity(wire::CitySettings {
            keep_warm: Some(kernel::KeepWarm::FiveMinute),
            effort: None,
            search: None,
            catalog: None,
            skill_shelves: Some(vec!["relative/skills".to_owned()]),
            idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, b"relative-shelf"),
        }))
        .unwrap_err();

    assert_eq!(refused.code(), &kernel::AxCode::ConfigInvalid);
    assert_eq!(std::fs::read(&file).ok(), before);
}

#[test]
fn a_refused_search_setting_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = opened(dir.path());
    let file = kernel::layout::CityLayout::new(dir.path()).city_config();
    let before = std::fs::read(&file).ok();

    let refused = worker
        .handle(configure(custom("unlisted"), b"unlisted"))
        .unwrap_err();

    assert_eq!(
        (*refused.code(), std::fs::read(&file).ok()),
        (kernel::AxCode::ConfigInvalid, before)
    );
}

#[test]
fn a_refused_catalog_writes_nothing_beside_an_accepted_search() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = opened(dir.path());
    let file = kernel::layout::CityLayout::new(dir.path()).city_config();
    let before = std::fs::read(&file).ok();
    let wire::Command::ConfigureCity(settings) = configure(custom("brave"), b"catalog") else {
        panic!("a frame for the city's own layer");
    };

    let refused = worker
        .handle(wire::Command::ConfigureCity(wire::CitySettings {
            catalog: Some(kernel::config::ExposureTable {
                tools: [("Not A Tool".to_owned(), kernel::config::Exposure::Off)].into(),
                namespaces: std::collections::BTreeMap::new(),
                skills: std::collections::BTreeMap::new(),
            }),
            ..settings
        }))
        .unwrap_err();

    assert_eq!(
        (*refused.code(), std::fs::read(&file).ok()),
        (kernel::AxCode::ConfigInvalid, before)
    );
}
