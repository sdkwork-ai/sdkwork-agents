import type { ExpertTeamMember } from './expert-team-member';

export interface ExpertTeamRecord {
  teamId: string;
  /** The team's catalog division (bare code). Cross-division builtin teams omit it, and a client matches those through their members. */
  divisionCode?: string | null;
  /** The team's avatar locator (a Drive node reference or an https:// URL); null when no avatar was uploaded and the client renders its deterministic fallback. */
  avatarUri: string | null;
  name: string;
  description: string;
  tags: string[];
  goal: string;
  /** The team's shared constraints. The catalog authors them once, so every locale serves the same text. */
  constraints: string;
  deliveryRequirements: string;
  examples: string[];
  coordinatorMode: 'template' | 'custom';
  coordinatorTemplateId: 'general' | 'product' | 'technical' | 'content' | 'data' | 'research';
  /** A custom coordinator's own prompt; empty for a template coordinator, whose text the app resolves from coordinatorTemplateId. */
  coordinatorPrompt: string;
  /** IAM role codes allowed to see the team; an empty list means every role. */
  allowedRoleCodes: string[];
  locale: 'zh-CN' | 'en-US';
  members: ExpertTeamMember[];
}
