import type { AgentCategoryRecord } from './agent-category-record';

export interface AgentCategoryTemplateApplyResult {
  templateCode: string;
  templateVersion: string;
  industryCode: string;
  createdCount: number;
  reusedCount: number;
  totalCount: number;
  items: AgentCategoryRecord[];
}
