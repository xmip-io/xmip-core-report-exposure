use std::assert_matches;

use xcore::settings::Applies;

use report::finding::{Action, Behind, Finding, State};
use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::quest::AtRest;
use report::regulation::{Regulation, Regulations, Requirement};

use crate::{Exposure, Reach};

const KEPT: &str = "Where what Xmip keeps is kept";
const KEYS: &str = "Who holds the keys";
const SENT: &str = "Where Messages are sent";
const UNASKED: &str = "Nothing sent unasked";

/// A regulation that asks the four, each where its article says it, as
/// every regulation module that cites them asks them.
struct Exposed;

const FOUR: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "Article 1",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "Article 2",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "Article 3",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "Article 4",
    },
];

impl Regulation for Exposed {
    fn name(&self) -> &'static str {
        "Exposed"
    }

    fn title(&self) -> &'static str {
        "A regulation asking the four"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        FOUR
    }
}

/// What the four find of `composed` for the requirement `name`.
fn found<'c>(composed: &'c Composed, name: &str) -> Finding<'c> {
    composed
        .probed_with(&Exposed)
        .into_requirement(name)
        .expect("an exposure requirement")
        .finding
}

#[test]
fn the_four_are_named_once_each_with_the_citation_given_it() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(Exposed))
            .expect("held"),
    );
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&Exposed);
    let rows: Vec<_> = probed.rows().map(|row| (row.name, row.citation)).collect();
    assert_eq!(
        rows,
        [
            (KEPT, "Article 1"),
            (KEYS, "Article 2"),
            (SENT, "Article 3"),
            (UNASKED, "Article 4"),
        ]
    );
}

#[test]
fn what_the_node_keeps_itself_is_evidence_of_where_and_whose_keys() {
    let composed = Composed::of("[store]\nkey_store = \"xmip-core-secret-file\"\n");
    let kept = found(&composed, KEPT);
    assert_eq!(kept.state(), State::Evidence);
    assert!(
        kept.says().contains("runtime, administration, audit"),
        "{}",
        kept.says()
    );
    assert_eq!(kept.behind(), []);
    assert_eq!(kept.actions(), []);
    let keys = found(&composed, KEYS);
    assert_eq!(keys.state(), State::Evidence);
    assert_eq!(
        keys.behind(),
        [Behind::setting("store.key_store", "xmip-core-secret-file")]
    );
    assert_eq!(keys.actions(), []);
}

#[test]
fn what_the_listed_storage_nodes_keep_is_evidence_naming_them_and_no_keys_here() {
    let composed = Composed::of("[storage]\nnodes = [\"storage-1.example:7443\"]\n")
        .kept("runtime", AtRest::StorageNodes)
        .kept("administration", AtRest::StorageNodes)
        .kept("audit", AtRest::StorageNodes);
    let nodes = Behind::setting("storage.nodes", "storage-1.example:7443");
    let kept = found(&composed, KEPT);
    assert_eq!(kept.state(), State::Evidence);
    assert_eq!(kept.behind(), std::slice::from_ref(&nodes));
    let keys = found(&composed, KEYS);
    assert_eq!(keys.state(), State::NotApplicable);
    assert_eq!(keys.behind(), [nodes]);
}

#[test]
fn a_database_server_is_a_gap_closed_outside_xmip_for_where_and_for_keys() {
    let composed = Composed::of(
        "[runtime]\nstorage = \"postgresql\"\nconnection = \"host=db-1 dbname=xmip_runtime\"\n",
    )
    .kept("runtime", AtRest::Server("postgresql"));
    for name in [KEPT, KEYS] {
        let finding = found(&composed, name);
        assert_eq!(finding.state(), State::Gap, "{name}");
        assert_eq!(
            finding.behind(),
            [Behind::setting("runtime.storage", "postgresql")],
            "{name}"
        );
        assert_matches!(finding.actions(), [Action::Outside { .. }], "{name}");
    }
}

#[test]
fn each_send_location_is_a_gap_its_partys_agreement_closes() {
    let composed = Composed::of(LOCATIONS);
    let sent = found(&composed, SENT);
    assert_eq!(sent.state(), State::Gap);
    assert_eq!(sent.behind(), [Behind::location(Applies::Send, "out")]);
    let [Action::Outside { says }] = sent.actions() else {
        panic!("one action, outside Xmip");
    };
    assert!(says.contains("jurisdiction"), "{says}");
}

#[test]
fn a_node_sending_nothing_has_no_destination_to_probe() {
    let receiving = "[[receive_locations]]\nname = \"in\"\naddress = \"https://h/in\"\n";
    let composed = Composed::of(receiving);
    let sent = found(&composed, SENT);
    assert_eq!(sent.state(), State::NotApplicable);
    assert_eq!(sent.behind(), []);
}

#[test]
fn nothing_sent_unasked_is_evidence_resting_on_the_offline_record() {
    for composed in [Composed::of(""), Composed::of(LOCATIONS)] {
        let unasked = found(&composed, UNASKED);
        assert_eq!(unasked.state(), State::Evidence);
        assert_eq!(unasked.behind(), [Behind::Record("ADR-0045")]);
        assert_eq!(unasked.actions(), []);
    }
}
