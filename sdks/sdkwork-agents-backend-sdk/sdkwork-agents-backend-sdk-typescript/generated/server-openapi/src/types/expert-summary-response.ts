import type { ExpertSummary } from './expert-summary';

/** Expert summary response following SdkWorkApiResponse envelope. */
export interface ExpertSummaryResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & ExpertSummary;
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
