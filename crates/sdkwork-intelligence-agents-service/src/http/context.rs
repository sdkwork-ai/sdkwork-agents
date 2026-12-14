use crate::response::ApiProblem;
use crate::validation::{
    normalize_organization_scope_id, parse_organization_id, parse_owner_user_id, parse_tenant_id,
};
use sdkwork_agent_kernel::PolicySubject;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRequestContext {
    pub tenant_id: String,
    pub organization_id: Option<String>,
    pub owner_user_id: String,
    pub subject_id: String,
    /// Permission/OAuth scopes used for `PolicySubject` authorization.
    ///
    /// These are **not** IAM roles and must never drive catalog role
    /// visibility.
    pub roles: Vec<String>,
    /// IAM role codes resolved by the identity provider from role bindings.
    ///
    /// This is the only field catalog visibility may use. It is populated
    /// from `WebRequestPrincipal::role_codes()` at the real Web Framework
    /// boundary; an empty list is "no role held", never "all roles".
    pub viewer_role_codes: Vec<String>,
    /// W3C trace id resolved from `traceparent` or `x-sdkwork-trace-id` at the gateway boundary.
    pub trace_id: Option<String>,
    /// Server request id used as the Problem+json fallback correlation when no trace id is present.
    pub request_id: Option<String>,
}

impl AgentRequestContext {
    pub fn new(tenant_id: impl Into<String>, owner_user_id: impl Into<String>) -> Self {
        let owner_user_id = owner_user_id.into();
        Self {
            tenant_id: tenant_id.into(),
            organization_id: None,
            subject_id: owner_user_id.clone(),
            owner_user_id,
            roles: Vec::new(),
            viewer_role_codes: Vec::new(),
            trace_id: None,
            request_id: None,
        }
    }

    pub fn with_organization_id(mut self, organization_id: impl Into<String>) -> Self {
        // The organization scope crosses from the IAM string plane
        // (`iamorg-<uuid>`) into the agents numeric plane here; normalize
        // once so every downstream `parse_organization_id` sees a numeric
        // scope that still identifies exactly this organization.
        self.organization_id = normalize_organization_scope_id(&organization_id.into());
        self
    }

    pub fn with_subject_id(mut self, subject_id: impl Into<String>) -> Self {
        self.subject_id = subject_id.into();
        self
    }

    pub fn with_roles(mut self, roles: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.roles = roles.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_viewer_role_codes(
        mut self,
        roles: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.viewer_role_codes = roles.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_trace_id(mut self, trace_id: impl Into<String>) -> Self {
        self.trace_id = Some(trace_id.into());
        self
    }

    pub fn with_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }

    fn subject(&self) -> PolicySubject {
        let mut subject = PolicySubject::new(self.subject_id.clone(), self.tenant_id.clone());
        for role in &self.roles {
            subject = subject.with_role(role.clone());
        }
        subject
    }
}

#[derive(Debug, Clone)]
pub(crate) struct RequestScope {
    pub(crate) tenant_id: String,
    pub(crate) organization_id: String,
    pub(crate) owner_user_id: String,
    pub(crate) subject: PolicySubject,
    /// Server-resolved IAM role codes for catalog visibility only.
    pub(crate) viewer_role_codes: Vec<String>,
}

impl RequestScope {
    pub(crate) fn from_context(context: AgentRequestContext) -> Self {
        let subject = context.subject();
        // Idempotent: contexts built through `with_organization_id` are
        // already numeric; contexts assembled field-by-field still get
        // the string-plane -> numeric mapping here.
        let organization_id = context
            .organization_id
            .as_deref()
            .and_then(normalize_organization_scope_id)
            .unwrap_or_else(|| "0".to_string());
        Self {
            tenant_id: context.tenant_id.clone(),
            organization_id,
            owner_user_id: context.owner_user_id.clone(),
            subject,
            viewer_role_codes: context.viewer_role_codes.clone(),
        }
    }

    pub(crate) fn owner_scope(&self) -> Result<Option<u64>, ApiProblem> {
        parse_owner_user_id(&self.owner_user_id)
            .map(Some)
            .map_err(ApiProblem::from_kernel_error)
    }

    /// Ownership *evidence* for self-service authorization, as opposed to
    /// [`Self::owner_scope`] which is a data-scope filter.
    ///
    /// Ownership evidence must never fail a request: an absent or unparsable
    /// user id simply means "ownership not proven", and the caller then falls
    /// back to the management-permission branch. Failing here instead would
    /// reject requests that the data-scope filter has no reason to reject —
    /// every no-principal and service-to-service caller, for instance.
    /// Unproven ownership is always the safe direction: it never grants.
    pub(crate) fn owner_evidence(&self) -> Option<u64> {
        self.owner_scope().ok().flatten()
    }

    pub(crate) fn subject(&self) -> &PolicySubject {
        &self.subject
    }

    pub(crate) fn tenant_id_u64(&self) -> Result<u64, ApiProblem> {
        parse_tenant_id(self.tenant_id.as_str()).map_err(ApiProblem::from_kernel_error)
    }

    /// Parsed organization scope; contexts without an explicit organization
    /// resolve to the platform sentinel `0`.
    pub(crate) fn organization_id_u64(&self) -> Result<u64, ApiProblem> {
        parse_organization_id(self.organization_id.as_str()).map_err(ApiProblem::from_kernel_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope_for(organization_id: &str) -> RequestScope {
        RequestScope::from_context(
            AgentRequestContext::new("100001", "30001").with_organization_id(organization_id),
        )
    }

    #[test]
    fn iam_organization_scope_resolves_to_its_own_numeric_scope() {
        // Production regression: `agents.list` answered 40001
        // (`organization_id must be int64 string`) for every enterprise
        // session because the IAM string-plane id reached the numeric
        // parser verbatim.
        let enterprise = scope_for("iamorg-25d391c8-2a37-41f4-8b66-5d03f235147e");
        let mapped = enterprise
            .organization_id_u64()
            .expect("enterprise scope must resolve numerically");
        assert_ne!(
            mapped, 0,
            "an enterprise scope is never the tenant sentinel"
        );

        let other = scope_for("iamorg-00000000-0000-4000-8000-000000000001");
        assert_ne!(
            mapped,
            other.organization_id_u64().expect("other enterprise scope"),
            "distinct enterprises must resolve to distinct scopes"
        );
    }

    #[test]
    fn numeric_and_absent_organization_scopes_keep_their_meaning() {
        assert_eq!(
            scope_for("0")
                .organization_id_u64()
                .expect("sentinel scope"),
            0
        );
        assert_eq!(
            scope_for("200001")
                .organization_id_u64()
                .expect("legacy numeric scope"),
            200001
        );
        let absent = RequestScope::from_context(AgentRequestContext::new("100001", "30001"));
        assert_eq!(
            absent.organization_id_u64().expect("absent scope"),
            0,
            "absent organization resolves to the tenant-wide sentinel"
        );
    }
}
