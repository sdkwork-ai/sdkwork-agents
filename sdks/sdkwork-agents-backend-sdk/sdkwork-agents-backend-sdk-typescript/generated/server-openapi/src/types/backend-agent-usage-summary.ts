import type { BackendAgentUsageGroup } from './backend-agent-usage-group';

/** Tenant usage totals over the filter window plus, when `group_by` was requested, the per-dimension grouped totals. */
export interface BackendAgentUsageSummary {
  turnCount: string;
  sessionCount: string;
  inputTokens: string;
  outputTokens: string;
  cachedTokens: string;
  /** inputTokens + outputTokens. Cached tokens are a subset of the input tokens and are not added again. */
  totalTokens: string;
  /** Present only when the request supplied `group_by`; ordered by totalTokens descending, then turnCount descending, then key ascending. A `department` grouping reports the single `unattributed` group because no durable department attribution exists. */
  groups?: BackendAgentUsageGroup[];
}
