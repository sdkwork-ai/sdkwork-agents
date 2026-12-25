import type { ExpertPublicMarketPublicationRecord } from './expert-public-market-publication-record';
import type { SdkWorkPageData } from './sdk-work-page-data';

/** Paginated organization public-market expert publication list following SdkWorkApiResponse envelope. */
export interface ExpertPublicMarketPublicationListResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & SdkWorkPageData & { items: ExpertPublicMarketPublicationRecord[]; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
