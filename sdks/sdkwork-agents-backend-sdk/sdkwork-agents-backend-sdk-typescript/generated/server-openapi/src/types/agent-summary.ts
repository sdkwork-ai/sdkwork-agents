/** Tenant-wide managed agent counters for the list filters. */
export interface AgentSummary {
  /** Every matching row, regardless of status. */
  total: string;
  /** Matching rows whose status is `active`. */
  active: string;
  /** Matching rows whose kind is `local-execution`. */
  localExecution: string;
  /** Matching rows whose status is `archived`. */
  archived: string;
}
