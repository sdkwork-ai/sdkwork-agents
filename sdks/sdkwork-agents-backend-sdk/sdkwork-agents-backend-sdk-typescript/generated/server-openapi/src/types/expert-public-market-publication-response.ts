import type { ExpertPublicMarketPublicationRecord } from './expert-public-market-publication-record';
import type { SdkWorkResourceData } from './sdk-work-resource-data';

/** Published expert publication linkage following SdkWorkApiResponse envelope. */
export interface ExpertPublicMarketPublicationResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item: ExpertPublicMarketPublicationRecord; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
