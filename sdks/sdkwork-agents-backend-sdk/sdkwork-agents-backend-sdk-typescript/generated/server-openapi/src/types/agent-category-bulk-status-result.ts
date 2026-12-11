import type { AgentStatus } from './agent-status';

export interface AgentCategoryBulkStatusResult {
  /** Rows moved by the flip; `0` when nothing sat at the source status (the command is idempotent). */
  updatedCount: number;
  sourceStatus: AgentStatus;
  targetStatus: AgentStatus;
}
