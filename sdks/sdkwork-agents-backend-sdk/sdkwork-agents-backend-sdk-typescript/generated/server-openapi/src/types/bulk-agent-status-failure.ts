export interface BulkAgentStatusFailure {
  /** The HTTP status a single-agent call would have answered. */
  httpStatus: number;
  message: string;
}
