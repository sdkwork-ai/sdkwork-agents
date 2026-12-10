/** Audited bounded usage export document plus coverage facts. */
export interface BackendAgentUsageExport {
  /** RFC 4180 CSV document with a header row; always present, even for an empty export. */
  csv: string;
  rowCount: string;
  /** True when more rows matched the filters than the hard service-side row cap allowed. */
  truncated: boolean;
}
