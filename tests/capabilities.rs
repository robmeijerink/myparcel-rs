mod common;

use myparcel_rs::Reported;
use myparcel_rs::capabilities::{self, CapabilitiesResponse, CapabilityOption, ContractDefinition};
use myparcel_rs::enums::*;
use myparcel_rs::shipments::ShipmentOption;
use serde_json::{Value, json};

fn fixture_json(name: &str) -> Value {
    serde_json::from_str(&common::fixture(name)).unwrap()
}

fn option() -> Value {
    json!({"isSelectedByDefault": false, "isRequired": false, "requires": [], "excludes": []})
}

fn mixed_capabilities() -> CapabilitiesResponse {
    serde_json::from_value(json!({
        "results": [
            {
                "carrier": "BRAND_NEW",
                "packageTypes": ["PACKAGE"],
                "deliveryTypes": ["STANDARD_DELIVERY"],
                "transactionTypes": ["B2C"],
                "collo": {"max": 1},
                "options": {"requiresSignature": option()},
                "physicalProperties": {}
            },
            {
                "carrier": "POSTNL",
                "packageTypes": ["PACKAGE", "CRATE"],
                "deliveryTypes": ["DRONE_DELIVERY", "STANDARD_DELIVERY"],
                "transactionTypes": ["B2C", "C2C"],
                "collo": {"max": 1},
                "options": {
                    "requiresSignature": option(),
                    "tracked": option(),
                    "brandNewOption": option(),
                    "insurance": option()
                },
                "physicalProperties": {}
            }
        ]
    }))
    .unwrap()
}

#[test]
fn flags_are_found_by_their_capabilities_name() {
    assert_eq!(
        ShipmentOption::from_capabilities_name("requiresSignature"),
        Some(ShipmentOption::Signature)
    );
    assert_eq!(
        ShipmentOption::from_capabilities_name("tracked"),
        Some(ShipmentOption::Tracked)
    );
    assert_eq!(
        ShipmentOption::from_capabilities_name("requiresCashOnDelivery"),
        None
    );
    assert_eq!(ShipmentOption::from_capabilities_name("signature"), None);
    assert_eq!(ShipmentOption::from_capabilities_name("brandNew"), None);
    assert_eq!(ShipmentOption::from_capabilities_name(""), None);
}

#[test]
fn flags_round_trip_through_their_capabilities_name() {
    for option in ShipmentOption::ALL {
        if let Some(name) = option.capabilities_name() {
            assert_eq!(ShipmentOption::from_capabilities_name(name), Some(*option));
        }
    }
}

#[test]
fn capabilities_options_map_to_their_shipments_name() {
    for (name, expected) in [
        ("requiresSignature", Some("signature")),
        ("sameDayDelivery", Some("same_day_delivery")),
        ("tracked", Some("tracked")),
        ("insurance", Some("insurance")),
        ("requiresCashOnDelivery", Some("cash_on_delivery")),
        ("printReturnLabelAtDropOff", Some("printerless_return")),
        ("requires_signature", None),
        ("brandNew", None),
        ("", None),
    ] {
        assert_eq!(
            capabilities::shipments_option_name(name),
            expected,
            "{name}"
        );
    }
}

#[test]
fn every_capability_option_has_a_shipments_name() {
    for option in CapabilityOption::ALL {
        assert!(
            capabilities::shipments_option_name(option.as_str()).is_some(),
            "{option}"
        );
    }
}

#[test]
fn flags_and_shipments_names_agree() {
    for option in CapabilityOption::ALL {
        if let Some(flag) = ShipmentOption::from_capabilities_name(option.as_str()) {
            assert_eq!(
                capabilities::shipments_option_name(option.as_str()),
                Some(flag.as_str())
            );
        }
    }
}

#[test]
fn supported_drops_what_the_shipments_endpoint_cannot_take() {
    let supported = mixed_capabilities().supported();

    assert_eq!(supported.results.len(), 1);
    let postnl = &supported.results[0];
    assert_eq!(postnl.carrier, Reported::Known(CarrierV2::PostNl));
    assert_eq!(
        postnl.package_types,
        vec![Reported::Known(PackageTypeV2::Package)]
    );
    assert_eq!(
        postnl.delivery_types,
        vec![Reported::Known(DeliveryTypeV2::Standard)]
    );
    assert_eq!(
        postnl
            .options
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["requiresSignature", "tracked"]
    );
    assert!(postnl.insurance.is_some());
    assert_eq!(postnl.transaction_types.len(), 2, "not a shipments value");
}

#[test]
fn supported_keeps_a_known_response_as_it_is() {
    let response: CapabilitiesResponse =
        serde_json::from_value(fixture_json("capabilities")).unwrap();
    assert_eq!(response.clone().supported(), response);
}

#[test]
fn an_unknown_carrier_is_not_a_supported_capability() {
    let response: CapabilitiesResponse =
        serde_json::from_value(fixture_json("capabilities_unknown")).unwrap();
    let capability = response.results.into_iter().next().unwrap();
    assert_eq!(capability.supported(), None);
}

#[test]
fn supported_drops_from_contract_definitions_too() {
    let unknown: ContractDefinition = serde_json::from_value(json!({
        "carrier": "BRAND_NEW",
        "packageTypes": ["PACKAGE"],
        "deliveryTypes": [],
        "transactionTypes": ["B2C"],
        "collo": {"max": 1},
        "options": {}
    }))
    .unwrap();
    assert_eq!(unknown.supported(), None);

    let mixed: ContractDefinition = serde_json::from_value(json!({
        "carrier": "DPD",
        "packageTypes": ["PACKAGE", "CRATE"],
        "deliveryTypes": ["DRONE_DELIVERY"],
        "transactionTypes": ["B2C"],
        "collo": {"max": 1},
        "options": {
            "hideSender": {"isSelectedByDefault": false, "isRequired": false},
            "brandNewOption": {"isSelectedByDefault": false, "isRequired": false}
        }
    }))
    .unwrap();
    let supported = mixed.supported().unwrap();
    assert_eq!(
        supported.package_types,
        vec![Reported::Known(PackageTypeV2::Package)]
    );
    assert!(supported.delivery_types.is_empty());
    assert_eq!(
        supported
            .options
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["hideSender"]
    );
}

#[test]
fn capabilities_serialize_as_the_api_sent_them() {
    let fixture = fixture_json("capabilities");
    let response: CapabilitiesResponse = serde_json::from_value(fixture.clone()).unwrap();
    assert_eq!(serde_json::to_value(&response).unwrap(), fixture);
}

#[test]
fn contract_definitions_serialize_as_the_api_sent_them() {
    let fixture = fixture_json("contract_definitions")["items"][0].clone();
    let definition: ContractDefinition = serde_json::from_value(fixture.clone()).unwrap();
    assert_eq!(serde_json::to_value(&definition).unwrap(), fixture);
}

#[test]
fn unknown_values_survive_serialization() {
    let response = mixed_capabilities();
    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["results"][0]["carrier"], "BRAND_NEW");
    assert_eq!(value["results"][1]["packageTypes"][1], "CRATE");
    assert_eq!(value["results"][1]["deliveryTypes"][0], "DRONE_DELIVERY");
    assert_eq!(value["results"][1]["transactionTypes"][1], "C2C");
    assert!(value["results"][1]["options"]["brandNewOption"].is_object());
    assert!(value["results"][1]["options"]["insurance"].is_object());

    let again: CapabilitiesResponse = serde_json::from_value(value).unwrap();
    assert_eq!(again, response);
}

#[test]
fn contract_definitions_keep_lists_and_insurance_when_serialized() {
    let api = json!({
        "carrier": "POSTNL",
        "packageTypes": ["PACKAGE"],
        "deliveryTypes": ["STANDARD_DELIVERY"],
        "transactionTypes": ["B2C"],
        "collo": {"max": 1},
        "options": {
            "requiresSignature": {
                "isSelectedByDefault": false,
                "isRequired": false,
                "requires": ["recipientOnlyDelivery"]
            },
            "insurance": {
                "isSelectedByDefault": false,
                "isRequired": false,
                "insuredAmount": {"max": {"currency": "EUR", "amount": 500000}}
            }
        }
    });
    let definition: ContractDefinition = serde_json::from_value(api.clone()).unwrap();
    assert_eq!(serde_json::to_value(&definition).unwrap(), api);
}

#[test]
fn fractional_measures_keep_their_fraction() {
    let mut fixture = fixture_json("capabilities");
    fixture["results"][0]["physicalProperties"]["weight"]["min"]["value"] = json!(0.5);
    let response: CapabilitiesResponse = serde_json::from_value(fixture.clone()).unwrap();
    assert_eq!(serde_json::to_value(&response).unwrap(), fixture);
}
