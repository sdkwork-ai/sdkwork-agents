/** Filters for the audited usage export. Mirrors the usage record filters without pagination; the service-side hard row cap and explicit truncation flag bound the result. */
export interface BackendAgentUsageExportRequest {
  agentId?: string;
  sessionId?: string;
  modelId?: string;
  /** Member dimension filter (decimal int64 string). */
  userId?: string;
  /** Department dimension filter. Matches the turn creation-time department snapshot; snapshot-less rows never match. */
  departmentId?: string;
  /** Application dimension filter (managed agent definition id). */
  applicationId?: string;
  from?: string;
  to?: string;
}
