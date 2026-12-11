import type { AgentStatus } from './agent-status';
import type { Int64String } from './int64-string';

export interface BulkAgentStatusRequest {
  /** Explicit agent ids to move (bounded). Omitted or empty selects the tenant-wide mode. */
  agentIds?: string[];
  /** Optional category narrowing for the tenant-wide mode. */
  categoryCode?: string;
  targetStatus: AgentStatus;
  /** Per-agent optimistic-concurrency tokens, keyed by agent id. */
  expectedVersions?: Record<string, Int64String>;
  requestedAt?: string;
}
