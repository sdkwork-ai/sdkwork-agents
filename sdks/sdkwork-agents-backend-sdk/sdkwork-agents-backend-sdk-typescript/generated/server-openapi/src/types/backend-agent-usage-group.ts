/** One grouped usage total for the requested dimension. `key` is the stable dimension identifier (decimal member id, agent/application id, or `unattributed`); `label` mirrors the key because display names are owned by the calling console and are never fabricated here. */
export interface BackendAgentUsageGroup {
  key: string;
  label: string;
  turnCount: string;
  sessionCount: string;
  inputTokens: string;
  outputTokens: string;
  cachedTokens: string;
  totalTokens: string;
}
