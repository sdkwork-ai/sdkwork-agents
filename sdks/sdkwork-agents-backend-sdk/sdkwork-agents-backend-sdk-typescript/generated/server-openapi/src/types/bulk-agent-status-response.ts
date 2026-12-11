import type { BulkAgentStatusResult } from './bulk-agent-status-result';

/** Bulk agent status result following the SdkWorkApiResponse envelope. */
export interface BulkAgentStatusResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & BulkAgentStatusResult;
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
