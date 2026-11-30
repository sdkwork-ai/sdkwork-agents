import type { ExpertFeaturedShelfRecord } from './expert-featured-shelf-record';
import type { SdkWorkPageData } from './sdk-work-page-data';

/** Curated expert shelf list response following SdkWorkApiResponse envelope. */
export interface ExpertFeaturedShelfListResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & SdkWorkPageData & { items: ExpertFeaturedShelfRecord[]; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
