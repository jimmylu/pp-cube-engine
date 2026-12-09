//! The gateway's copies of the two contracts are the services' files, byte
//! for byte: a change to either service's contract reaches the gateway, or
//! this fails.

fn same(copy: &str, original: &str) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../");
    let copy_text = std::fs::read(format!("{root}pp-semantic-gateway/proto/{copy}")).unwrap();
    let original_text = std::fs::read(format!("{root}{original}")).unwrap();
    assert!(
        copy_text == original_text,
        "crates/pp-semantic-gateway/proto/{copy} differs from crates/{original}; copy it again"
    );
}

#[test]
fn the_proto_copies_are_the_services_files() {
    same("metric.proto", "pp-semantic-service/proto/metric.proto");
    same(
        "catalogue.proto",
        "pp-semantic-catalogue-service/proto/catalogue.proto",
    );
}
