/** Tenant-wide expert catalog counters for the list filters. */
export interface ExpertSummary {
  /** Every matching expert row. */
  total: string;
  /** Matching expert rows with a non-empty `badgeCode`. */
  featured: string;
}
