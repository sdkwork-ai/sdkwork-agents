export interface AgentManagementProfile {
  author?: string;
  avatar?: string;
  categoryId?: string;
  color?: string;
  /** Catalog cover image reference resolved through SDKWork media. */
  coverImage?: string;
  debugMode?: boolean;
  /** Agent-level default execution target. Resolution order is request override, session placement affinity, this default, deployment default, built-in in-process. */
  executionRoute?: 'in_process' | 'cloud' | 'host';
  iconName?: string;
  jsonMode?: boolean;
  knowledgeBaseIds?: string[];
  memoryEnabled?: boolean;
  model?: string;
  skillIds?: string[];
  /** Ordered catalog screenshot references (App Store style). */
  screenshots?: string[];
  suggestedPrompts?: string[];
  systemPrompt?: string;
  temperature?: number;
  toolIds?: string[];
  type?: 'normal' | 'independent';
  users?: string;
  voiceIds?: string[];
  welcomeMessage?: string;
}
