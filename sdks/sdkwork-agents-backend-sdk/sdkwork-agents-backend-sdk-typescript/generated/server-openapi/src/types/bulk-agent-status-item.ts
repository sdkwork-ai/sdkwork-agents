import type { AgentStatus } from './agent-status';
import type { BulkAgentStatusFailure } from './bulk-agent-status-failure';
import type { Int64String } from './int64-string';

export interface BulkAgentStatusItem {
  agentId: string;
  ok: boolean;
  status?: AgentStatus;
  version?: Int64String;
  error?: BulkAgentStatusFailure;
}
