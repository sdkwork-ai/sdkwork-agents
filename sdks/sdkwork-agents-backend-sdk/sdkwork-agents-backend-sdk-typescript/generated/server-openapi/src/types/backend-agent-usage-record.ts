/** One turn-level usage fact with the backend-admin reporting dimensions. `applicationId` is the Agents-owned application identity (the managed agent definition id). `departmentId` is absent when the row carries no department attribution; absence is the honest unattributed state. */
export interface BackendAgentUsageRecord {
  turnId: string;
  sessionId: string;
  agentId: string;
  /** Agents-owned application identity, equal to the managed agent definition id. */
  applicationId: string;
  /** Durable member attribution (`ownerUserId`) as a decimal int64 string. */
  userId: string;
  /** Retained for parity with the app-api usage record shape; equal to `userId` on this surface. */
  ownerUserId: string;
  /** Absent when no durable department attribution exists. Departments are owned by `sdkwork-iam`; the value is never fabricated. */
  departmentId?: string;
  status: 'requested' | 'running' | 'completed' | 'failed' | 'cancelled';
  modelId?: string;
  providerId?: string;
  inputTokens: string;
  outputTokens: string;
  cachedTokens: string;
  createdAt: string;
  completedAt?: string;
}
