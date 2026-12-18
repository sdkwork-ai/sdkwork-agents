import type { AgentSummary } from './agent-summary';

/** Managed agent summary response following SdkWorkApiResponse envelope. */
export interface AgentSummaryResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & AgentSummary;
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
