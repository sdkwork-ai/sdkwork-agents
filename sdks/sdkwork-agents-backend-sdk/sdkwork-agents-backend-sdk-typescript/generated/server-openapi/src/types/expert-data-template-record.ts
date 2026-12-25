import type { ExpertDataTemplateItemRecord } from './expert-data-template-item-record';

export interface ExpertDataTemplateRecord {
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
  requiredCategoryCodes: string[];
  itemCount: number;
  items: ExpertDataTemplateItemRecord[];
}
