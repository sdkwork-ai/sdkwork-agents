import type { ExpertDataTemplateCatalog } from './expert-data-template-catalog';
import type { SdkWorkResourceData } from './sdk-work-resource-data';

/** Expert data template catalog response following the SdkWorkApiResponse envelope. */
export interface ExpertDataTemplateCatalogResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item: ExpertDataTemplateCatalog; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
