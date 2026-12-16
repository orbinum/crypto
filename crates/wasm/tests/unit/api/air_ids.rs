//! `air_ids` names every transfer shape, and each id is the one the AIR crate gives.

use orbinum_air::transfer::Shape;
use orbinum_air::unshield;
use orbinum_wasm::api;
use serde_json::json;

#[test]
fn air_ids_name_every_transfer_shape() {
    let ids: serde_json::Value = serde_json::from_str(&api::air_ids()).unwrap();
    for n in [2, 4, 8] {
        assert_eq!(
            ids["transfer"][format!("n{n}")],
            json!(format!("orbinum/transfer/v1-n{n}"))
        );
    }
}

#[test]
fn every_id_is_the_air_crates() {
    let ids: serde_json::Value = serde_json::from_str(&api::air_ids()).unwrap();
    assert_eq!(
        ids,
        json!({
            "unshield": unshield::AIR_ID,
            "unshieldCall": unshield::CALL_AIR_ID,
            "transfer": {
                "n2": Shape::N2.air_id(),
                "n4": Shape::N4.air_id(),
                "n8": Shape::N8.air_id(),
            },
        })
    );
}
