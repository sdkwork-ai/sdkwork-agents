import type { AgentCategoryTemplateApplyResult } from './agent-category-template-apply-result';
import type { SdkWorkResourceData } from './sdk-work-resource-data';

/** Applied expert category template result following the SdkWorkApiResponse envelope. */
export interface AgentCategoryTemplateApplyResultResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item: AgentCategoryTemplateApplyResult; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
