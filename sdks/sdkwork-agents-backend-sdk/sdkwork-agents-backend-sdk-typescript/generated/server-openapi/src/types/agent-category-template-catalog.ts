import type { AgentCategoryTemplateIndustryRecord } from './agent-category-template-industry-record';
import type { AgentCategoryTemplateRecord } from './agent-category-template-record';

export interface AgentCategoryTemplateCatalog {
  catalogVersion: string;
  updatedAt: string;
  industries: AgentCategoryTemplateIndustryRecord[];
  templates: AgentCategoryTemplateRecord[];
}
