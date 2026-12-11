import type { AgentCategoryBulkStatusResult } from './agent-category-bulk-status-result';

/** Bulk category status result following the SdkWorkApiResponse envelope. */
export interface AgentCategoryBulkStatusResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & AgentCategoryBulkStatusResult;
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
