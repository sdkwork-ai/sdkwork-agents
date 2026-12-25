import type { AgentCategoryTemplateNodeRecord } from './agent-category-template-node-record';

export interface AgentCategoryTemplateRecord {
  templateCode: string;
  industryCode: string;
  industryName: string;
  industryNameEn: string;
  name: string;
  nameEn: string;
  description: string;
  descriptionEn: string;
  version: string;
  sortOrder: number;
  quickStart: boolean;
  nodeCount: number;
  maxDepth: number;
  nodes: AgentCategoryTemplateNodeRecord[];
}
