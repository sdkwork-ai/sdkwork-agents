import type { AgentCategoryTemplateCatalog } from './agent-category-template-catalog';
import type { SdkWorkResourceData } from './sdk-work-resource-data';

/** Expert category template catalog response following the SdkWorkApiResponse envelope. */
export interface AgentCategoryTemplateCatalogResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item: AgentCategoryTemplateCatalog; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
