use std::collections::BTreeMap;

use thiserror::Error;

use crate::{CaptureRoute, CaptureScenario, CaptureStateIdRef};

#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum CaptureCatalogValidationError {
    #[error("duplicate capture {kind} id `{id}`")]
    DuplicateId { kind: &'static str, id: String },
    #[error("capture route default `{id}` is missing from ROUTES")]
    MissingDefaultRoute { id: String },
    #[error("capture {kind} id `{id}` is not present in the typed {kind} list")]
    UnknownId { kind: &'static str, id: String },
    #[error("capture {kind} value `{value_id}` has metadata id `{spec_id}`")]
    MismatchedId {
        kind: &'static str,
        value_id: String,
        spec_id: String,
    },
    #[error("capture {kind} id `{id}` is missing matching metadata")]
    MissingMetadata { kind: &'static str, id: String },
}

/// Validates that a route catalog is internally consistent.
///
/// # Errors
///
/// Returns [`CaptureCatalogValidationError`] when route ids are duplicated, the
/// default route is absent, parser output disagrees with typed routes, or route
/// metadata is incomplete or differs between lists, `id()`, and lookup.
pub fn validate_capture_routes<R: CaptureRoute>() -> Result<(), CaptureCatalogValidationError> {
    let default_id = R::DEFAULT.spec().id();
    if !R::ROUTES.contains(&R::DEFAULT) {
        return Err(CaptureCatalogValidationError::MissingDefaultRoute {
            id: default_id.to_owned(),
        });
    }

    let mut routes = BTreeMap::new();
    for &route in R::ROUTES {
        let spec = route.spec();
        let id = spec.id();
        if routes.insert(id, (route, spec)).is_some() {
            return Err(duplicate("route", id));
        }

        match R::from_id(id) {
            Ok(parsed) if parsed == route => {},
            Ok(parsed) => {
                return Err(CaptureCatalogValidationError::MismatchedId {
                    kind: "route",
                    value_id: parsed.spec().id().to_owned(),
                    spec_id: id.to_owned(),
                });
            },
            Err(_) => {
                return Err(CaptureCatalogValidationError::UnknownId {
                    kind: "route",
                    id: id.to_owned(),
                });
            },
        }
    }

    let variants = index_metadata(
        "route",
        &routes,
        R::VARIANTS.iter().map(|spec| (spec.id(), spec)),
    )?;
    let typed = index_metadata(
        "route",
        &routes,
        R::ROUTE_SPECS
            .iter()
            .map(|variant| (variant.spec.id(), variant)),
    )?;
    for (id, (route, spec)) in routes {
        let variant = typed[id];
        // Launchers and output paths use id(), which a manual catalog can override.
        let value_id = variant.route.id();
        let spec_id = variant.spec.id();
        if value_id != spec_id {
            return Err(CaptureCatalogValidationError::MismatchedId {
                kind: "route",
                value_id: value_id.to_owned(),
                spec_id: spec_id.to_owned(),
            });
        }
        if route != variant.route || spec != variant.spec || spec != *variants[id] {
            return Err(missing_metadata("route", spec_id));
        }
    }

    Ok(())
}

/// Validates that a scenario catalog is internally consistent.
///
/// # Errors
///
/// Returns [`CaptureCatalogValidationError`] when scenario ids are duplicated,
/// invalid, disagree with `id_ref()` or parser output, or have inconsistent metadata.
pub fn validate_capture_scenarios<S: CaptureScenario>() -> Result<(), CaptureCatalogValidationError>
{
    let kind = "scenario";
    let mut scenarios = BTreeMap::new();
    for &scenario in S::SCENARIOS {
        let id = scenario.id();
        CaptureStateIdRef::try_new(id).map_err(|_| CaptureCatalogValidationError::UnknownId {
            kind,
            id: id.to_owned(),
        })?;
        if scenarios.insert(id, scenario).is_some() {
            return Err(duplicate(kind, id));
        }
        if S::from_id(id) != Ok(scenario) {
            return Err(CaptureCatalogValidationError::UnknownId {
                kind,
                id: id.to_owned(),
            });
        }
    }

    index_metadata(kind, &scenarios, S::VARIANTS.iter().map(|&id| (id, ())))?;
    let specs = index_metadata(
        kind,
        &scenarios,
        S::SPECS.iter().map(|spec| (spec.id(), spec)),
    )?;
    let typed = index_metadata(
        kind,
        &scenarios,
        S::SCENARIO_SPECS
            .iter()
            .map(|variant| (variant.spec.id(), variant)),
    )?;

    for (id, scenario) in scenarios {
        let variant = typed[id];
        if variant.value.id() != id {
            return Err(CaptureCatalogValidationError::MismatchedId {
                kind,
                value_id: variant.value.id().to_owned(),
                spec_id: id.to_owned(),
            });
        }
        // The default spec() searches by value and panics if the value is absent.
        if scenario != variant.value {
            return Err(missing_metadata(kind, id));
        }
        let value_id = scenario.id_ref().as_str();
        if value_id != id {
            return Err(CaptureCatalogValidationError::MismatchedId {
                kind,
                value_id: value_id.to_owned(),
                spec_id: id.to_owned(),
            });
        }
        let actual = scenario.spec();
        if actual.id() != id {
            return Err(CaptureCatalogValidationError::MismatchedId {
                kind,
                value_id: id.to_owned(),
                spec_id: actual.id().to_owned(),
            });
        }
        if actual != *specs[id] || actual != variant.spec {
            return Err(missing_metadata(kind, id));
        }
    }

    Ok(())
}

// Metadata may be listed in a different order from the typed values. Check
// exact ID coverage before comparing the corresponding entries by key.
fn index_metadata<T, M>(
    kind: &'static str,
    items: &BTreeMap<&'static str, T>,
    entries: impl IntoIterator<Item = (&'static str, M)>,
) -> Result<BTreeMap<&'static str, M>, CaptureCatalogValidationError> {
    let mut seen = BTreeMap::new();
    for (id, entry) in entries {
        if seen.insert(id, entry).is_some() {
            return Err(duplicate(kind, id));
        }
        if !items.contains_key(id) {
            return Err(CaptureCatalogValidationError::UnknownId {
                kind,
                id: id.to_owned(),
            });
        }
    }
    for id in items.keys() {
        if !seen.contains_key(id) {
            return Err(missing_metadata(kind, id));
        }
    }
    Ok(seen)
}

fn missing_metadata(kind: &'static str, id: &str) -> CaptureCatalogValidationError {
    CaptureCatalogValidationError::MissingMetadata {
        kind,
        id: id.to_owned(),
    }
}

fn duplicate(kind: &'static str, id: &str) -> CaptureCatalogValidationError {
    CaptureCatalogValidationError::DuplicateId {
        kind,
        id: id.to_owned(),
    }
}
