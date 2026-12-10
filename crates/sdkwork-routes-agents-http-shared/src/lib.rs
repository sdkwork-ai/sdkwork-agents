//! Shared HTTP route manifests and sdkwork-web-framework bootstrap for agents managed store surfaces.

mod generated {
    include!(concat!(env!("OUT_DIR"), "/agent_app_routes.rs"));
    include!(concat!(env!("OUT_DIR"), "/agent_backend_routes.rs"));
    include!(concat!(env!("OUT_DIR"), "/agent_open_routes.rs"));
    include!(concat!(env!("OUT_DIR"), "/agent_combined_routes.rs"));
}

mod web_bootstrap;

pub use generated::{APP_ROUTES, BACKEND_ROUTES, COMBINED_ROUTES, OPEN_ROUTES};

pub use web_bootstrap::{
    agent_request_context_injector, agents_realtime_origin_policy, app_route_manifest,
    backend_route_manifest, build_served_combined_router, combined_route_manifest,
    open_route_manifest, wrap_router_with_web_framework, wrap_router_with_web_framework_from_env,
    wrap_router_with_web_framework_using, ADMIN_ROUTES, REALTIME_ROUTES, REMOTE_ROUTES,
};

pub use sdkwork_intelligence_agents_service::{AgentHttpState, AgentRequestContext};

#[cfg(test)]
mod route_manifest_contracts {
    use super::*;

    #[test]
    fn generated_route_manifests_are_non_empty() {
        assert!(!APP_ROUTES.is_empty());
        assert!(!BACKEND_ROUTES.is_empty());
        assert!(!OPEN_ROUTES.is_empty());
        assert!(!COMBINED_ROUTES.is_empty());
    }

    #[test]
    fn route_manifest_helpers_build_from_generated_slices() {
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/agents")
            .is_some());
        assert!(backend_route_manifest()
            .match_route("GET", "/backend/v3/api/ai/agents")
            .is_some());
        assert!(open_route_manifest()
            .match_route("GET", "/agent/v3/api/ai/agents")
            .is_some());
        assert!(combined_route_manifest()
            .match_route("GET", "/app/v3/api/ai/agents")
            .is_some());
    }

    #[test]
    fn app_and_combined_manifests_carry_the_remote_transport_device_authority() {
        use sdkwork_web_contract::RouteAuth;

        for manifest in [app_route_manifest(), combined_route_manifest()] {
            for (method, path, operation_id, auth) in [
                (
                    "POST",
                    "/app/v3/api/ai/devices/register",
                    "agents.devices.register",
                    RouteAuth::DualToken,
                ),
                (
                    "POST",
                    "/app/v3/api/ai/devices/refresh",
                    "agents.devices.refresh",
                    RouteAuth::Public,
                ),
                (
                    "GET",
                    "/app/v3/api/ai/devices",
                    "agents.devices.list",
                    RouteAuth::DualToken,
                ),
                (
                    "GET",
                    "/app/v3/api/ai/devices/device-1",
                    "agents.devices.retrieve",
                    RouteAuth::DualToken,
                ),
                (
                    "DELETE",
                    "/app/v3/api/ai/devices/device-1",
                    "agents.devices.delete",
                    RouteAuth::DualToken,
                ),
            ] {
                let matched = manifest
                    .match_route(method, path)
                    .unwrap_or_else(|| panic!("manifest must carry {method} {path}"));
                assert_eq!(operation_id, matched.operation_id);
                assert_eq!(auth, matched.auth);
            }
        }
    }

    #[test]
    fn remote_transport_device_routes_are_app_api_surface_routes() {
        use sdkwork_web_core::{classify_api_surface, WebApiSurface, WebRequestContextProfile};

        // The Web Framework refuses an unclassified API surface before any
        // handler runs, so the published paths must classify as app-api. This
        // pins the prefix choice the endpoints' reachability depends on.
        let profile = WebRequestContextProfile::default();
        for path in [
            "/app/v3/api/ai/devices/register",
            "/app/v3/api/ai/devices/refresh",
            "/app/v3/api/ai/devices",
            "/app/v3/api/ai/devices/device-1",
        ] {
            assert_eq!(
                WebApiSurface::AppApi,
                classify_api_surface(path, &profile),
                "{path} must be served by the app-api surface"
            );
        }
    }

    #[test]
    fn app_and_combined_manifests_carry_the_realtime_upgrade_routes() {
        use sdkwork_web_contract::RouteAuth;

        let realtime = sdkwork_intelligence_agents_service::realtime::REALTIME_WS_PATH;
        let device_realtime =
            sdkwork_intelligence_agents_service::realtime::DEVICE_REALTIME_WS_PATH;
        assert_eq!("/app/v3/api/ai/realtime/ws", realtime);
        assert_eq!("/app/v3/api/ai/devices/realtime/ws", device_realtime);

        for manifest in [app_route_manifest(), combined_route_manifest()] {
            let route = manifest
                .match_route("GET", realtime)
                .unwrap_or_else(|| panic!("manifest must carry GET {realtime}"));
            assert_eq!("agents.realtime.ws", route.operation_id);
            assert_eq!(RouteAuth::DualToken, route.auth);

            let route = manifest
                .match_route("GET", device_realtime)
                .unwrap_or_else(|| panic!("manifest must carry GET {device_realtime}"));
            assert_eq!("agents.devices.realtime.ws", route.operation_id);
            assert_eq!(RouteAuth::Public, route.auth);
        }
    }

    #[test]
    fn the_realtime_upgrade_paths_classify_as_app_api_surface_routes() {
        use sdkwork_web_core::{classify_api_surface, WebApiSurface, WebRequestContextProfile};

        let profile = WebRequestContextProfile::default();
        for path in [
            sdkwork_intelligence_agents_service::realtime::REALTIME_WS_PATH,
            sdkwork_intelligence_agents_service::realtime::DEVICE_REALTIME_WS_PATH,
        ] {
            assert_eq!(
                WebApiSurface::AppApi,
                classify_api_surface(path, &profile),
                "{path} must be served by the app-api surface"
            );
        }
    }

    #[test]
    fn backend_and_combined_manifests_carry_the_administration_routes() {
        use sdkwork_web_contract::RouteAuth;

        // (method, path, operation id, required permission, dual-token auth)
        let expected = [
            (
                "DELETE",
                "/backend/v3/api/ai/agents/agent.1",
                "agents.delete",
                "ai.agents.manage",
            ),
            (
                "POST",
                "/backend/v3/api/ai/agents/bulk_status",
                "agents.bulkStatus.update",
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
        ];

        for manifest in [backend_route_manifest(), combined_route_manifest()] {
            for (method, path, operation_id, permission) in expected {
                let route = manifest
                    .match_route(method, path)
                    .unwrap_or_else(|| panic!("manifest must carry {method} {path}"));
                assert_eq!(operation_id, route.operation_id);
                assert_eq!(
                    RouteAuth::DualToken,
                    route.auth,
                    "{method} {path} must stay a dual-token backend route"
                );
                assert_eq!(
                    Some(permission),
                    route.required_permission,
                    "{method} {path} must require {permission}"
                );
            }
        }
    }

    #[test]
    fn the_administration_routes_are_backend_only() {
        // The app surface keeps the caller-scoped device authority; the
        // administration paths must not be reachable as consumer routes.
        let app = app_route_manifest();
        for (method, path) in [
            ("GET", "/backend/v3/api/ai/devices"),
            ("DELETE", "/backend/v3/api/ai/agents/agent.1"),
            ("GET", "/backend/v3/api/ai/client_instances"),
        ] {
            assert!(
                app.match_route(method, path).is_none(),
                "app manifest must not serve {method} {path}"
            );
        }
    }

    #[test]
    fn app_route_manifest_carries_the_expert_catalog_surface() {
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/expert_divisions")
            .is_some());
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/experts")
            .is_some());
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/experts/{slug}")
            .is_some());
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/expert_teams")
            .is_some());
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/expert_teams/{teamId}")
            .is_some());
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/expert_personas")
            .is_some());
        assert!(app_route_manifest()
            .match_route("GET", "/app/v3/api/ai/expert_collections")
            .is_some());
        assert!(backend_route_manifest()
            .match_route("GET", "/backend/v3/api/experts/featured_shelves")
            .is_some());
        assert!(backend_route_manifest()
            .match_route(
                "PUT",
                "/backend/v3/api/experts/featured_shelves/{scope}/{shelfCode}"
            )
            .is_some());
    }

    #[test]
    fn backend_route_manifest_mirrors_the_expert_catalog_read_surface() {
        // The backend-admin catalog mounts the same handlers as the app surface,
        // so the generated backend manifest must carry the mirrored routes.
        let manifest = backend_route_manifest();
        for (path, operation_id) in [
            (
                "/backend/v3/api/ai/expert_divisions",
                "agents.experts.divisions.list",
            ),
            ("/backend/v3/api/ai/experts", "agents.experts.list"),
            (
                "/backend/v3/api/ai/experts/{slug}",
                "agents.experts.retrieve",
            ),
            ("/backend/v3/api/ai/expert_teams", "agents.expertTeams.list"),
            (
                "/backend/v3/api/ai/expert_teams/{teamId}",
                "agents.expertTeams.retrieve",
            ),
            (
                "/backend/v3/api/ai/expert_personas",
                "agents.expertPersonas.list",
            ),
            (
                "/backend/v3/api/ai/expert_collections",
                "agents.expertCollections.list",
            ),
            (
                "/backend/v3/api/experts/featured_shelves",
                "agents.featuredShelves.list",
            ),
        ] {
            let matched = manifest
                .match_route("GET", path)
                .unwrap_or_else(|| panic!("backend manifest must carry {path}"));
            assert_eq!(matched.operation_id, operation_id);
        }
    }

    #[test]
    fn backend_route_manifest_carries_the_expert_team_write_surface() {
        // Teams are maintained from the administration console, so the
        // generated backend manifest must carry the create/replace/delete
        // operations next to the catalog reads.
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
                .unwrap_or_else(|| panic!("backend manifest must carry {method} {path}"));
            assert_eq!(matched.operation_id, operation_id);
        }
    }
}
