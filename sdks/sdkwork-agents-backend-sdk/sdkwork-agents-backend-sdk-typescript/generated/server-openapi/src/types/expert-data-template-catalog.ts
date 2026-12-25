import type { AgentCategoryTemplateIndustryRecord } from './agent-category-template-industry-record';
import type { ExpertDataTemplateRecord } from './expert-data-template-record';

export interface ExpertDataTemplateCatalog {
  catalogVersion: string;
  updatedAt: string;
  industries: AgentCategoryTemplateIndustryRecord[];
  templates: ExpertDataTemplateRecord[];
}
