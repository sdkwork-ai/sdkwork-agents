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

#[test]
fn backend_summary_routes_reuse_their_list_permissions() {
    let manifest = backend_route_manifest();
    for (path, operation_id, permission) in [
        (
            "/backend/v3/api/ai/agents/summary",
            "agents.summary.retrieve",
            "agent.business.list",
        ),
        (
            "/backend/v3/api/ai/experts/summary",
            "agents.experts.summary.retrieve",
            "ai.agents.read",
        ),
    ] {
        let matched = manifest
            .match_route("GET", path)
            .unwrap_or_else(|| panic!("missing backend summary route {path}"));
        assert_eq!(matched.operation_id, operation_id);
        assert_eq!(matched.auth, RouteAuth::DualToken);
        assert_eq!(matched.required_permission, Some(permission));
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

/// The tenant-owned expert team writes are manifest gated by the manage
/// permission: creating, replacing and deleting all mutate the catalog the app
/// market serves.
#[test]
fn backend_expert_team_writes_require_the_manage_permission() {
    let manifest = backend_route_manifest();
    for (method, path, operation_id) in [
        (
            "POST",
            "/backend/v3/api/ai/expert_teams",
            "agents.expertTeams.create",
        ),
        (
            "PUT",
            "/backend/v3/api/ai/expert_teams/{teamId}",
            "agents.expertTeams.update",
        ),
        (
            "DELETE",
            "/backend/v3/api/ai/expert_teams/{teamId}",
            "agents.expertTeams.delete",
        ),
    ] {
        let matched = manifest
            .match_route(method, path)
            .unwrap_or_else(|| panic!("missing expert team {method} {path} route"));
        assert_eq!(matched.operation_id, operation_id);
        assert_eq!(
            matched.required_permission,
            Some("ai.agents.manage"),
            "{method} {path} must require the manage permission"
        );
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

/// The administration surface (agent lifecycle, devices, client instances) is
/// manifest gated by the registered `ai.agents.read` / `ai.agents.manage`
/// catalogue codes. These routes administer in-memory registries rather than
/// managed-store rows, so they are hand-declared next to the generated backend
/// manifest; this test pins paths, auth, and permissions together.
#[test]
fn backend_administration_routes_are_dual_token_and_permission_gated() {
    let manifest = backend_route_manifest();
    for (method, path, operation_id, permission) in [
        (
            "DELETE",
            "/backend/v3/api/ai/agents/agent.1",
            "agents.delete",
            "ai.agents.manage",
        ),
        (
            "POST",
            "/backend/v3/api/ai/agents/bulk_status",
            "agents.bulkStatus",
            "ai.agents.manage",
        ),
        (
            "GET",
            "/backend/v3/api/ai/devices",
            "agents.devices.list",
            "ai.agents.read",
        ),
        (
            "GET",
            "/backend/v3/api/ai/devices/device.host.1",
            "agents.devices.retrieve",
            "ai.agents.read",
        ),
        (
            "POST",
            "/backend/v3/api/ai/devices/device.host.1/revoke",
            "agents.devices.revoke",
            "ai.agents.manage",
        ),
        (
            "GET",
            "/backend/v3/api/ai/client_instances",
            "agents.clientInstances.list",
            "ai.agents.read",
        ),
        (
            "DELETE",
            "/backend/v3/api/ai/client_instances/instance.1",
            "agents.clientInstances.delete",
            "ai.agents.manage",
        ),
    ] {
        let matched = manifest
            .match_route(method, path)
            .unwrap_or_else(|| panic!("missing administration route {method} {path}"));
        assert_eq!(matched.operation_id, operation_id);
        assert_eq!(
            matched.auth,
            RouteAuth::DualToken,
            "{method} {path} must require the dual-token auth boundary"
        );
        assert_eq!(
            matched.required_permission,
            Some(permission),
            "{method} {path} must require {permission}"
        );
    }
}
