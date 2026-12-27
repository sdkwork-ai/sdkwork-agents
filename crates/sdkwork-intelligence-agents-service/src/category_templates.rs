//! Backend-maintained industry templates for expert division categories.
//!
//! The catalog is versioned initialization data owned by this backend. Every
//! template node is an `expert-*` category code; applying a template creates
//! missing nodes parent-first in the caller's resolved login scope and reuses
//! existing codes untouched, so repeated application is idempotent.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use sdkwork_agent_kernel::{KernelError, KernelResult};
use serde::{Deserialize, Serialize};

use crate::agent_category::{
    validate_upsert_command, AgentCategoryRecord, AgentCategoryStatus, AgentCategoryStore,
    UpsertAgentCategoryCommand,
};

const CATEGORY_TEMPLATES_JSON: &str = include_str!("category_templates.json");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTemplateIndustryRecord {
    pub industry_code: String,
    pub name: String,
    pub name_en: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTemplateNodeRecord {
    pub code: String,
    #[serde(default)]
    pub parent_code: Option<String>,
    pub name: String,
    pub name_en: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub description_en: Option<String>,
    pub sort_order: i32,
    #[serde(default)]
    pub icon_ref: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTemplateRecord {
    pub template_code: String,
    pub industry_code: String,
    pub industry_name: String,
    pub industry_name_en: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    pub version: String,
    pub sort_order: i32,
    #[serde(default)]
    pub quick_start: bool,
    pub node_count: u32,
    pub max_depth: u32,
    pub nodes: Vec<CategoryTemplateNodeRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTemplateCatalog {
    pub catalog_version: String,
    pub updated_at: String,
    pub industries: Vec<CategoryTemplateIndustryRecord>,
    pub templates: Vec<CategoryTemplateRecord>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyCategoryTemplateCommand {
    #[serde(default)]
    pub locale: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTemplateApplyResult {
    pub template_code: String,
    pub template_version: String,
    pub industry_code: String,
    pub created_count: u32,
    pub reused_count: u32,
    pub total_count: u32,
    pub items: Vec<AgentCategoryRecord>,
}

/// Parses and returns the backend-maintained template catalog.
pub fn category_template_catalog() -> CategoryTemplateCatalog {
    static CATALOG: OnceLock<CategoryTemplateCatalog> = OnceLock::new();
    CATALOG
        .get_or_init(|| serde_json::from_str(CATEGORY_TEMPLATES_JSON).unwrap_or_default())
        .clone()
}

/// Looks up one template by its stable code.
pub fn find_category_template(template_code: &str) -> Option<CategoryTemplateRecord> {
    category_template_catalog()
        .templates
        .into_iter()
        .find(|template| template.template_code == template_code)
}

fn parse_template_locale(locale: Option<&str>) -> KernelResult<bool> {
    match locale.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("zh-CN") => Ok(false),
        Some("en-US") => Ok(true),
        Some(other) => Err(KernelError::validation(format!(
            "locale must be zh-CN or en-US: {other}"
        ))),
    }
}

/// Initializes one industry expert-category template in the caller's exact
/// login scope. Existing category codes are reused untouched; missing nodes
/// are created parent-first.
pub fn apply_category_template(
    store: &dyn AgentCategoryStore,
    tenant_id: u64,
    organization_id: u64,
    operator_id: u64,
    template_code: &str,
    locale: Option<&str>,
) -> KernelResult<CategoryTemplateApplyResult> {
    let english = parse_template_locale(locale)?;
    let template_code = template_code.trim();
    let template = find_category_template(template_code).ok_or_else(|| {
        KernelError::not_found(format!("expert category template {template_code}"))
    })?;
    let existing_records = store.list(tenant_id, organization_id)?;
    let mut existing: HashMap<String, AgentCategoryRecord> = existing_records
        .into_iter()
        .map(|record| (record.category_code.clone(), record))
        .collect();
    let mut items = Vec::with_capacity(template.nodes.len());
    let mut created_count = 0_u32;
    let mut reused_count = 0_u32;
    for node in &template.nodes {
        if let Some(found) = existing.get(&node.code) {
            reused_count = reused_count.saturating_add(1);
            items.push(found.clone());
            continue;
        }
        let parent_id = match node.parent_code.as_deref() {
            None => None,
            Some(parent_code) => Some(
                existing
                    .get(parent_code)
                    .map(|record| record.id)
                    .ok_or_else(|| {
                        KernelError::validation(format!(
                            "category template node {} references missing parent {parent_code}",
                            node.code
                        ))
                    })?,
            ),
        };
        let name = if english {
            node.name_en.trim()
        } else {
            node.name.trim()
        };
        let description = if english {
            node.description_en.as_deref().map(str::trim)
        } else {
            node.description.as_deref().map(str::trim)
        }
        .filter(|value| !value.is_empty())
        .map(str::to_string);
        let command = UpsertAgentCategoryCommand {
            category_code: node.code.clone(),
            name: name.to_string(),
            description,
            parent_id,
            sort_order: node.sort_order,
            icon_ref: node.icon_ref.clone(),
            tags: node.tags.clone(),
            attributes: BTreeMap::new(),
            status: Some(AgentCategoryStatus::Active),
            expected_version: None,
        };
        let validated = validate_upsert_command(&command)?;
        let stored = store.upsert(tenant_id, organization_id, operator_id, &validated)?;
        existing.insert(node.code.clone(), stored.clone());
        created_count = created_count.saturating_add(1);
        items.push(stored);
    }
    Ok(CategoryTemplateApplyResult {
        template_code: template.template_code,
        template_version: template.version,
        industry_code: template.industry_code,
        created_count,
        reused_count,
        total_count: u32::try_from(items.len()).unwrap_or(u32::MAX),
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_category::InMemoryAgentCategoryStore;
    use std::collections::HashSet;

    #[test]
    fn catalog_is_consistent_and_covers_every_industry() {
        let catalog = category_template_catalog();
        assert!(!catalog.catalog_version.trim().is_empty());
        assert!(!catalog.updated_at.trim().is_empty());
        assert!(catalog.industries.len() >= 15);
        let industry_codes: HashSet<&str> = catalog
            .industries
            .iter()
            .map(|industry| industry.industry_code.as_str())
            .collect();
        for industry in &catalog.industries {
            assert!(!industry.name.trim().is_empty());
            assert!(!industry.name_en.trim().is_empty());
            assert!(catalog
                .templates
                .iter()
                .any(|template| template.industry_code == industry.industry_code));
        }
        let mut template_codes = HashSet::new();
        for template in &catalog.templates {
            assert!(template_codes.insert(template.template_code.as_str()));
            assert!(industry_codes.contains(template.industry_code.as_str()));
            assert!(!template.name.trim().is_empty());
            assert!(!template.name_en.trim().is_empty());
            assert!(!template.description.trim().is_empty());
            assert!(!template.description_en.trim().is_empty());
            assert_eq!(template.node_count, template.nodes.len() as u32);
            let codes: HashSet<&str> = template
                .nodes
                .iter()
                .map(|node| node.code.as_str())
                .collect();
            assert_eq!(codes.len(), template.nodes.len());
            for node in &template.nodes {
                assert!(node.code.starts_with("expert-"));
                assert!(!node.name.trim().is_empty());
                assert!(!node.name_en.trim().is_empty());
            }
            let mut max_depth = 0_u32;
            for (index, node) in template.nodes.iter().enumerate() {
                match node.parent_code.as_deref() {
                    None => max_depth = max_depth.max(1),
                    Some(parent) => {
                        let parent_index = template
                            .nodes
                            .iter()
                            .position(|candidate| candidate.code == parent)
                            .expect("parent is present");
                        assert!(parent_index < index);
                        assert!(template.nodes[parent_index].parent_code.is_none());
                        max_depth = max_depth.max(2);
                    }
                }
            }
            assert_eq!(template.max_depth, max_depth);
            assert!(template.max_depth <= 2);
        }
    }

    #[test]
    fn apply_is_idempotent_and_remaps_parents() {
        let store = InMemoryAgentCategoryStore::new();
        let first =
            apply_category_template(&store, 7, 42, 9, "experts-internet-tech", Some("en-US"))
                .expect("template applies");
        assert_eq!(first.created_count, first.total_count);
        assert_eq!(first.reused_count, 0);
        assert_eq!(first.total_count, 12);
        assert!(first
            .items
            .iter()
            .all(|item| item.category_code.starts_with("expert-internet-tech-")));
        assert!(first.items.iter().any(|item| item.name == "Engineering"));
        let child = first
            .items
            .iter()
            .find(|item| item.category_code == "expert-internet-tech-engineering-frontend")
            .expect("child category exists");
        let parent = first
            .items
            .iter()
            .find(|item| item.category_code == "expert-internet-tech-engineering")
            .expect("parent category exists");
        assert_eq!(child.parent_id, Some(parent.id));

        let second = apply_category_template(&store, 7, 42, 9, "experts-internet-tech", None)
            .expect("template re-applies");
        assert_eq!(second.created_count, 0);
        assert_eq!(second.reused_count, 12);
        assert_eq!(second.total_count, 12);
        assert!(apply_category_template(&store, 7, 42, 9, "missing-template", None).is_err());
        assert!(
            apply_category_template(&store, 7, 42, 9, "experts-internet-tech", Some("fr-FR"))
                .is_err()
        );
    }
}
