import type { AgentGrowthStage } from './agent-growth-stage';
import type { Int64String } from './int64-string';

export interface AgentGrowthState {
  tenantId: Int64String;
  organizationId: Int64String;
  agentId: string;
  stage: AgentGrowthStage;
  level: number;
  experiencePoints: Int64String;
  satiety: number;
  energy: number;
  mood: number;
  hygiene: number;
  health: number;
  affection: number;
  traits: string[];
  lastInteractionAt: string | null;
  evolvedAt: string | null;
  createdAt: string;
  updatedAt: string;
  version: Int64String;
}
