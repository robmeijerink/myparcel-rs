# Changelog

## Unreleased

Follows the PHP SDK 11.4.0.

- `ShipmentOption::from_capabilities_name` and `capabilities::shipments_option_name` map an
  option name of a capabilities response to the option of the shipments endpoints.
- `supported()` on `CapabilitiesResponse`, `Capability` and `ContractDefinition` leaves out the
  carriers, package types, delivery types and options that this version cannot send to the
  shipments endpoint.
- `CapabilitiesResponse`, `Capability`, `ContractDefinition` and the types they contain, `Price`
  included, implement `Serialize`, so a response can be stored and read back. Unknown values are
  kept as the API sent them.

## 0.2.0

- Uses reqwest 0.13.

## 0.1.0

Initial release, written against the Core API specification of 2026-04-16 and the Connect
specification 1.0.0.
