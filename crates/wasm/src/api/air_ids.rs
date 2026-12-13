//! `air_ids`: the identifiers of the statements this build proves, with their
//! parameters, as `{ unshield, unshieldCall, transfer: { n2, n4, n8 } }`.

use orbinum_air::transfer::Shape;
use orbinum_air::unshield;

pub fn air_ids() -> String {
    serde_json::json!({
        "unshield": unshield::AIR_ID,
        "unshieldCall": unshield::CALL_AIR_ID,
        "transfer": {
            "n2": Shape::N2.air_id(),
            "n4": Shape::N4.air_id(),
            "n8": Shape::N8.air_id(),
        },
    })
    .to_string()
}
