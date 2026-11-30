use sdkwork_routes_agents_backend_api::{backend_route_manifest, BACKEND_ROUTES};
use sdkwork_web_contract::{HttpMethod, RouteAuth};

fn http_method_name(method: HttpMethod) -> &'static str {
    match method {
        HttpMethod::Delete => "DELETE",
        HttpMethod::Get => "GET",
        HttpMethod::Patch => "PATCH",
        HttpMethod::Post => "POST",
        HttpMethod::Put => "PUT",
    }
}

#[test]
fn backend_route_manifest_covers_all_openapi_operations() {
    let manifest = backend_route_manifest();
    assert!(!BACKEND_ROUTES.is_empty());
    for entry in BACKEND_ROUTES {
        let matched = manifest
            .match_route(http_method_name(entry.method), entry.path)
            .unwrap_or_else(|| {
                panic!(
                    "missing http route manifest for {:?} {}",
                    entry.method, entry.path
                );
            });
        assert_eq!(matched.auth, RouteAuth::DualToken);
        assert_eq!(matched.operation_id, entry.operation_id);
    }
}

/// The backend-admin expert catalog reads are gated by the module's registered
/// agent read permission (`ai.agents.read`). The app-api catalog classification
/// is `ai.experts.read`, which is a consumer tier 0-2 code and is intentionally
/// not manifest gated; backend-admin reads must use a permission the IAM
/// catalog actually grants, otherwise every console read fails closed.
#[test]
fn backend_expert_catalog_routes_require_agents_read_permission() {
    let manifest = backend_route_manifest();
    for (operation_id, path) in [
        (
            "agents.experts.divisions.list",
            "/backend/v3/api/ai/expert_divisions",
        ),
        ("agents.experts.list", "/backend/v3/api/ai/experts"),
        (
            "agents.experts.retrieve",
            "/backend/v3/api/ai/experts/{slug}",
        ),
        ("agents.expertTeams.list", "/backend/v3/api/ai/expert_teams"),
        (
            "agents.expertTeams.retrieve",
            "/backend/v3/api/ai/expert_teams/{teamId}",
        ),
        (
            "agents.expertPersonas.list",
            "/backend/v3/api/ai/expert_personas",
        ),
        (
            "agents.expertCollections.list",
            "/backend/v3/api/ai/expert_collections",
        ),
    ] {
        let matched = manifest
            .match_route("GET", path)
            .unwrap_or_else(|| panic!("missing backend expert catalog route {path}"));
        assert_eq!(matched.operation_id, operation_id);
        assert_eq!(matched.required_permission, Some("ai.agents.read"));
    }
}

/// The unified expert featured-shelf surface is manifest gated: listing needs
/// the agent read permission, and the curation writes need manage.
#[test]
fn backend_featured_shelf_routes_require_the_expert_permissions() {
    let manifest = backend_route_manifest();
    let list = manifest
        .match_route("GET", "/backend/v3/api/experts/featured_shelves")
        .expect("featured shelf list route");
    assert_eq!(list.operation_id, "agents.featuredShelves.list");
    assert_eq!(list.required_permission, Some("ai.agents.read"));

    for method in ["PUT", "DELETE"] {
        let matched = manifest
            .match_route(
                method,
                "/backend/v3/api/experts/featured_shelves/{scope}/{shelfCode}",
            )
            .unwrap_or_else(|| panic!("missing featured shelf {method} route"));
        assert_eq!(
            matched.required_permission,
            Some("ai.agents.manage"),
            "{method} must require the manage permission"
        );
    }
}
