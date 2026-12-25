/** Command acceptance for an expert public-market mutation following SdkWorkApiResponse envelope. */
export interface ExpertPublicMarketCommandResponse {
  /** Numeric success result code. MUST be 0 on HTTP 2xx JSON bodies. See API_SPEC.md 鎼?5.3. */
  code: 0;
  data: unknown & { accepted: boolean; };
  /** Server-owned request correlation id. Clients MUST NOT supply this value. */
  traceId: string;
}
