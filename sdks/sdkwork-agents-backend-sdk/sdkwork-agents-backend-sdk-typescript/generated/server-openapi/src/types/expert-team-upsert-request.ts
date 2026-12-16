import type { ExpertTeamMemberCommand } from './expert-team-member-command';

/** Create or replace one expert team. The content is single-language: the request's `locale` selects which stored locale the text replaces, and the other locale keeps whatever the catalog already held (a Chinese edit never wipes the English copy, and the reverse). */
export interface ExpertTeamUpsertRequest {
  /** The team's business id. Required on create; on update the path carries it and a present body value must match it. */
  teamId?: string;
  /** The team's catalog division (bare code). Absent keeps the stored division on update and creates an unclassified team; an empty string clears it, and a value must name an existing expert division. */
  divisionCode?: string | null;
  /** The team's avatar locator. Absent keeps the stored avatar on update; an empty string (or null) clears it; a value must be a Drive node reference or an https:// URL. */
  avatarUri?: string | null;
  name: string;
  description: string;
  tags?: string[];
  goal: string;
  /** The team's shared constraints. Authored once, so every locale serves the same text. */
  constraints?: string;
  deliveryRequirements: string;
  examples?: string[];
  coordinatorMode: 'template' | 'custom';
  /** Required when `coordinatorMode` is `template`. */
  coordinatorTemplateId?: 'general' | 'product' | 'technical' | 'content' | 'data' | 'research';
  /** Required when `coordinatorMode` is `custom`; empty for a template coordinator. */
  coordinatorPrompt?: string;
  /** Catalog position. Absent keeps the stored position. */
  sortOrder?: number;
  /** IAM role codes allowed to see the team; an empty list means every role. */
  allowedRoleCodes?: string[];
  members: ExpertTeamMemberCommand[];
}
