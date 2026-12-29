import type { AgentGrowthState } from './agent-growth-state';
import type { SdkWorkResourceData } from './sdk-work-resource-data';

/** Single per-agent growth state response following SdkWorkApiResponse envelope. */
export interface AgentGrowthStateResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 搂15.3. */
  code: 0;
  data: unknown & SdkWorkResourceData & { item: AgentGrowthState; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
