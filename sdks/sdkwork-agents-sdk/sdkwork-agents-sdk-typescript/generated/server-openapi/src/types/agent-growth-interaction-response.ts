import type { AgentGrowthStage } from './agent-growth-stage';
import type { AgentGrowthState } from './agent-growth-state';
import type { Int64String } from './int64-string';
import type { SdkWorkResourceData } from './sdk-work-resource-data';

/** Per-agent growth interaction outcome with the updated state snapshot. */
export interface AgentGrowthInteractionResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 搂15.3. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item: { state: AgentGrowthState; kind: string; experienceGained: Int64String; stageBefore: AgentGrowthStage; stageAfter: AgentGrowthStage; levelBefore: Int64String; levelAfter: Int64String; evolved: boolean; decayApplied: Int64String; lowCarePenalty: boolean; }; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
