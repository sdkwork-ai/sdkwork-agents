export interface AgentGrowthInteractionRequest {
  /** Pet-raising interaction kind. Canonical values are feed, groom, play, train, rest, chat, heal, task_complete; documented aliases include talk, clean, sleep, and treat. */
  kind: string;
  idempotencyKey?: string;
  /** Calling product identifier such as aiot_dialogue or pet_app. */
  source?: string;
  traits?: string[];
}
