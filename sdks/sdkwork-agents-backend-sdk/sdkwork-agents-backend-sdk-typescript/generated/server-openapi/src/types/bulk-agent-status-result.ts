import type { BulkAgentStatusItem } from './bulk-agent-status-item';

export interface BulkAgentStatusResult {
  items: BulkAgentStatusItem[];
  total: number;
  succeeded: number;
  failed: number;
}
