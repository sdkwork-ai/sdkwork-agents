-- SDKWork expert market: the curated expert collections and the
-- per-expert editorial profile (usage count, badge, catalog order,
-- publish time). Hand-maintained: the catalog rows themselves are
-- generated into 003_expert_catalog.sql.

-- Deterministic id bases: profile 373000000000000001, collection
-- 374000000000000001, collection item 375000000000000001.

BEGIN;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000036, '100804c6-fb1c-47b0-8ebc-760c07cfc008', 100001, 0,
  'collection-primary-core', '小学核心学科', 'Primary Core Subjects',
  '小学语文、数学与英语的同步教学与基础辅导组合。', 'Synchronized teaching and foundational tutoring for primary Chinese, mathematics, and English.', 'primary-core',
  1, 24, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000361, '88f6c2b1-cf1d-4c05-8a33-20d949eb52a8', 100001, 0,
  'collection-primary-core', 'agent.expert.primary-math-teacher', 0,
  '小学数学', 'Primary Mathematics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000362, 'c7bb5545-11eb-4b76-837e-90d7f39a31ae', 100001, 0,
  'collection-primary-core', 'agent.expert.primary-chinese-teacher', 1,
  '小学语文', 'Primary Chinese',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000363, '6d7a8481-2a2b-49f5-8241-124a5080b54a', 100001, 0,
  'collection-primary-core', 'agent.expert.primary-english-teacher', 2,
  '小学英语', 'Primary English',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000037, '7d116aaf-fc43-48b2-8690-287befbc81f0', 100001, 0,
  'collection-primary-science', '小学科学素养', 'Primary Science & Citizenship',
  '小学科学、道德与法治和全科辅导的综合素养组合。', 'An integrated primary pod for science, ethics and law, and all-subject tutoring.', 'primary-science',
  1, 25, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000371, 'd4e475a0-8f80-4e7e-8e72-5ecc69214220', 100001, 0,
  'collection-primary-science', 'agent.expert.primary-science-teacher', 0,
  '小学科学', 'Primary Science',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000372, 'e0af5837-12bf-4dc5-8802-3a841e47733e', 100001, 0,
  'collection-primary-science', 'agent.expert.primary-morality-law-teacher', 1,
  '小学道德与法治', 'Primary Ethics & Law',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000373, '27685803-de04-4673-83a2-ff6a3ff13cd2', 100001, 0,
  'collection-primary-science', 'agent.expert.primary-all-subject-tutor', 2,
  '小学全科辅导', 'Primary All-Subject Tutor',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000038, '6e0939b9-49ea-46e1-8401-970d77fa8570', 100001, 0,
  'collection-primary-reading', '小学阅读与写作', 'Primary Reading & Writing',
  '小学阅读写作导师与语文、作文指导老师的表达提升组合。', 'An expression-building pod pairing the primary reading/writing mentor with Chinese and writing coaches.', 'primary-reading',
  1, 26, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000381, '4971f38c-e2ae-4e6c-86d5-a4debc8a72b6', 100001, 0,
  'collection-primary-reading', 'agent.expert.primary-reading-writing-mentor', 0,
  '小学阅读与写作', 'Primary Reading & Writing',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000382, '80b8ffdd-d384-485d-84a7-9370650119ac', 100001, 0,
  'collection-primary-reading', 'agent.expert.edu-k12-chinese', 1,
  'K12 语文', 'K12 Chinese',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000383, '030224b2-abc7-4a47-80cf-27c6853d929f', 100001, 0,
  'collection-primary-reading', 'agent.expert.k12-writing-coach', 2,
  'K12 作文指导', 'K12 Writing Coach',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000039, 'efced0ca-98ab-458d-89de-7b136910118b', 100001, 0,
  'collection-primary-to-middle', '小升初与中考', 'Primary-to-Middle & Zhongkao',
  '小升初、中考升学规划与高中志愿填报的升学衔接组合。', 'A transition pod for primary-to-middle admissions, zhongkao planning, and senior-high preference guidance.', 'primary-to-middle',
  1, 27, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000391, '8cba1479-0432-4d6d-85be-446f33aa6007', 100001, 0,
  'collection-primary-to-middle', 'agent.expert.primary-to-middle-school-advisor', 0,
  '小升初升学规划', 'Primary-to-Middle Planning',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000392, 'dfa3659c-d82b-4d6b-850d-5edcb6c78c72', 100001, 0,
  'collection-primary-to-middle', 'agent.expert.zhongkao-admissions-advisor', 1,
  '中考升学规划', 'Zhongkao Admissions',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000393, '0dcdae06-7020-4474-87b4-b60bd844f381', 100001, 0,
  'collection-primary-to-middle', 'agent.expert.gaokao-college-advisor', 2,
  '高考志愿填报', 'Gaokao Preferences',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000040, '325866ec-2f75-4233-806c-a8985e534722', 100001, 0,
  'collection-junior-core', '初中核心学科', 'Junior High Core Subjects',
  '初中语文、数学与英语的同步教学与中考辅导组合。', 'Synchronized teaching and zhongkao preparation for junior-high Chinese, mathematics, and English.', 'junior-core',
  1, 28, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000401, '3cb7e8be-ef76-4e6e-8824-988776279d0b', 100001, 0,
  'collection-junior-core', 'agent.expert.junior-high-math-teacher', 0,
  '初中数学', 'Junior High Mathematics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000402, '3a259666-b777-4b62-8a6c-e3bfb8ff8a51', 100001, 0,
  'collection-junior-core', 'agent.expert.junior-high-chinese-teacher', 1,
  '初中语文', 'Junior High Chinese',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000403, 'b9192bc5-bd1e-412c-83eb-8a98c287067a', 100001, 0,
  'collection-junior-core', 'agent.expert.junior-high-english-teacher', 2,
  '初中英语', 'Junior High English',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000041, 'a969ee39-b784-49ff-827b-b3685b1e831b', 100001, 0,
  'collection-junior-science', '初中理科辅导', 'Junior High Science Coaching',
  '初中物理、化学与生物的实验思维与中考辅导组合。', 'A junior-high science pod for physics, chemistry, and biology with experiments and zhongkao preparation.', 'junior-science',
  1, 29, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000411, 'ad6f31f0-4e21-4906-8f99-a96205f283ed', 100001, 0,
  'collection-junior-science', 'agent.expert.junior-high-physics-teacher', 0,
  '初中物理', 'Junior High Physics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000412, '430cdfb9-af77-4493-8c59-e79cba4fd665', 100001, 0,
  'collection-junior-science', 'agent.expert.junior-high-chemistry-teacher', 1,
  '初中化学', 'Junior High Chemistry',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000413, 'ffd3e397-1259-4bfa-8b6b-996b2aed903d', 100001, 0,
  'collection-junior-science', 'agent.expert.junior-high-biology-teacher', 2,
  '初中生物', 'Junior High Biology',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000042, '3e02878a-569a-43c3-8739-9210c4395d49', 100001, 0,
  'collection-junior-humanities', '初中文科综合', 'Junior High Humanities',
  '初中历史、地理与道德法治的阅读、材料分析与中考辅导组合。', 'A junior-high humanities pod for history, geography, and ethics and law with source analysis and zhongkao preparation.', 'junior-humanities',
  1, 30, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000421, '70ec2a9e-c866-48a0-899d-01c4be613d42', 100001, 0,
  'collection-junior-humanities', 'agent.expert.junior-high-history-teacher', 0,
  '初中历史', 'Junior High History',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000422, '405c1c14-8052-4384-825f-e213bc03a4ea', 100001, 0,
  'collection-junior-humanities', 'agent.expert.junior-high-geography-teacher', 1,
  '初中地理', 'Junior High Geography',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000423, 'e6d10c8f-4deb-424d-8dc1-6593a22c9072', 100001, 0,
  'collection-junior-humanities', 'agent.expert.junior-high-morality-law-teacher', 2,
  '初中道德与法治', 'Junior High Ethics & Law',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000043, 'e02a8422-bd14-4042-80ad-5876e2d3ab51', 100001, 0,
  'collection-junior-tech-health', '初中信息科技与健康', 'Junior High IT & Health',
  '初中信息科技、体育与健康及青少年心理的素养组合。', 'A literacy pod for junior-high IT, PE and health, and youth counselling.', 'junior-tech-health',
  1, 31, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000431, '8f2f3e6f-2109-4ac5-8e63-5584b4473800', 100001, 0,
  'collection-junior-tech-health', 'agent.expert.junior-high-information-technology-teacher', 0,
  '初中信息科技', 'Junior High IT',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000432, 'f0ee1968-0fc4-4ab0-8e62-e8f7f7d6c722', 100001, 0,
  'collection-junior-tech-health', 'agent.expert.junior-high-pe-health-teacher', 1,
  '初中体育与健康', 'Junior High PE & Health',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000433, 'c6e1066b-d69c-4bf6-8fda-5a4fe08fd711', 100001, 0,
  'collection-junior-tech-health', 'agent.expert.k12-youth-counselor', 2,
  '青少年心理辅导', 'Youth Counsellor',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000024, '8b7a8ac7-2aa7-40a6-8b2e-cbdc881383c9', 100001, 0,
  'collection-k12-growth', 'K12 成长陪伴', 'K12 Growth & Wellbeing',
  '班主任、家庭教育与青少年心理的成长支持组合。', 'A growth-support pod for homeroom routines, family education, and youth wellbeing.', 'k12-growth',
  1, 12, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000241, '384a5196-f4d6-4c32-894c-2ebc544c9734', 100001, 0,
  'collection-k12-growth', 'agent.expert.k12-homeroom-teacher', 0,
  'K12 班主任', 'K12 Homeroom Teacher',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000242, 'eb085fb6-7458-48c2-82e5-a5d5f35e2566', 100001, 0,
  'collection-k12-growth', 'agent.expert.k12-family-education-advisor', 1,
  '家庭教育指导', 'Family Education Advisor',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000243, '1c236bef-3e3b-4a38-89b9-4664da992fa4', 100001, 0,
  'collection-k12-growth', 'agent.expert.k12-youth-counselor', 2,
  '青少年心理辅导', 'Youth Counsellor',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000025, 'cce840f2-585c-4a0e-8b79-f3a63f3a0e9a', 100001, 0,
  'collection-k12-competition', 'K12 竞赛与国际', 'K12 Competitions & International',
  '数学与信息学竞赛训练，以及国际课程升学准备的拓展组合。', 'Extension pod for maths and informatics competitions plus international-curriculum preparation.', 'k12-competition',
  1, 13, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000251, 'ac8d1268-ef6a-4583-8e09-71079fdd47ed', 100001, 0,
  'collection-k12-competition', 'agent.expert.k12-math-competition-coach', 0,
  '数学竞赛', 'Math Competition Coach',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000252, '2ada5ac7-ab37-41f4-8eba-18bbe6729830', 100001, 0,
  'collection-k12-competition', 'agent.expert.k12-informatics-competition-coach', 1,
  '信息学竞赛', 'Informatics Competition Coach',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000253, '15d72297-15d7-4e90-84bd-49eb3dcbba52', 100001, 0,
  'collection-k12-competition', 'agent.expert.k12-international-curriculum-mentor', 2,
  '国际课程', 'International Curriculum',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000026, '443baa4f-d538-4dcf-80b2-01e9eec275a5', 100001, 0,
  'collection-k12-language-science', 'K12 语言与科学', 'K12 Language & Science',
  '英语口语、作文指导与科学实验探究的综合素养组合。', 'A literacy and enquiry pod for English speaking, essay writing, and science experiments.', 'k12-language-science',
  1, 14, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000261, 'efd8d45b-1df5-4c1e-8ec0-24884f553466', 100001, 0,
  'collection-k12-language-science', 'agent.expert.k12-english-speaking-coach', 0,
  '英语口语', 'English Speaking',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000262, 'b63017ee-9cec-4761-8949-530b2819999e', 100001, 0,
  'collection-k12-language-science', 'agent.expert.k12-writing-coach', 1,
  '作文指导', 'Writing Coach',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000263, '1817c15a-dc8b-4d7b-8549-65a5f1f7e9a3', 100001, 0,
  'collection-k12-language-science', 'agent.expert.k12-science-experiment-mentor', 2,
  '科学实验', 'Science Experiments',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000027, '5dd9fb7b-41ac-461e-8519-82d7fc4dcb95', 100001, 0,
  'collection-k12-learning-support', 'K12 个性化学习支持', 'K12 Personalized Learning Support',
  '特殊教育支持、学情诊断与个性化学习规划的支持组合。', 'Support pod for special-education needs, learning diagnosis, and personalized learning planning.', 'k12-learning-support',
  1, 15, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000271, '0be8e6d1-538c-469b-8db7-1127ffe7b296', 100001, 0,
  'collection-k12-learning-support', 'agent.expert.k12-special-education-mentor', 0,
  '特殊教育支持', 'Special Education Support',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000272, 'ce3fc02e-656b-464f-8f9c-37a5e6ec2408', 100001, 0,
  'collection-k12-learning-support', 'agent.expert.learning-diagnosis-assessor', 1,
  '学情诊断', 'Learning Diagnosis',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000273, '6bc5a80e-6d08-4790-844f-bf68fc735cf1', 100001, 0,
  'collection-k12-learning-support', 'agent.expert.personalized-learning-planner', 2,
  '个性化学习规划', 'Personalized Learning Plan',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000028, '9ae469f5-f117-4487-86ed-5131ba328e23', 100001, 0,
  'collection-university-science', '大学理科导师', 'University Science Mentors',
  '化学、生物与统计学大学课程的学科辅导组合。', 'Course mentors for university chemistry, biology, and statistics.', 'university-science',
  1, 16, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000281, '289a8ee0-0b52-414e-86c1-814b44cb12de', 100001, 0,
  'collection-university-science', 'agent.expert.uni-chemistry-mentor', 0,
  '大学化学', 'University Chemistry',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000282, '2f3c59c7-6ce8-408d-815e-ad6f79bb28c3', 100001, 0,
  'collection-university-science', 'agent.expert.uni-biology-mentor', 1,
  '大学生物', 'University Biology',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000283, 'e733417e-4215-4eec-80be-5e4597dfb513', 100001, 0,
  'collection-university-science', 'agent.expert.uni-statistics-mentor', 2,
  '大学统计', 'University Statistics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000029, 'f34c3acb-538f-4bd9-8728-6839bab1f6d8', 100001, 0,
  'collection-university-humanities', '大学人文社科导师', 'University Humanities & Social Science',
  '历史、哲学与心理学大学课程的学习与论证训练。', 'Course learning and argument practice for history, philosophy, and psychology.', 'university-humanities',
  1, 17, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000291, '2df5c3ac-ea7b-4973-82f5-113d24bcdc16', 100001, 0,
  'collection-university-humanities', 'agent.expert.uni-history-mentor', 0,
  '大学历史', 'University History',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000292, 'c19cf470-7159-4e35-8998-05ea520c14bb', 100001, 0,
  'collection-university-humanities', 'agent.expert.uni-philosophy-mentor', 1,
  '大学哲学', 'University Philosophy',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000293, '3670d08b-d83c-4740-8fa9-54d39a1c24f1', 100001, 0,
  'collection-university-humanities', 'agent.expert.uni-psychology-mentor', 2,
  '大学心理', 'University Psychology',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000030, '4d0dd137-f600-491c-8cd0-862ea2f285b9', 100001, 0,
  'collection-university-research', '大学科研与学术', 'University Research & Academic Skills',
  '学术写作、科研方法与创新创业竞赛的科研入门组合。', 'A research foundation pod for academic writing, research methods, and innovation competitions.', 'university-research',
  1, 18, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000301, 'a55879d0-e1d8-4cde-8d49-06a12cabf70d', 100001, 0,
  'collection-university-research', 'agent.expert.uni-academic-writing-coach', 0,
  '学术写作', 'Academic Writing',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000302, 'ceacf227-c3d2-49de-8a70-d6c609708862', 100001, 0,
  'collection-university-research', 'agent.expert.uni-research-methods-mentor', 1,
  '科研方法', 'Research Methods',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000303, 'c470b811-bfd5-491f-8f70-14d772fba471', 100001, 0,
  'collection-university-research', 'agent.expert.uni-innovation-competition-mentor', 2,
  '创新创业竞赛', 'Innovation Competitions',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000031, 'e4a52201-03a7-449b-8762-801bda5eba22', 100001, 0,
  'collection-university-business', '大学商科导师', 'University Business Mentors',
  '金融学、经济学与财务分析的学习与案例训练组合。', 'A business learning pod for finance, economics, and financial analysis.', 'university-business',
  1, 19, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000311, '12f6e178-0cd8-4266-8cbf-d122510e14ec', 100001, 0,
  'collection-university-business', 'agent.expert.uni-finance-mentor', 0,
  '大学金融学', 'University Finance',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000312, '13669544-1db3-4ca0-87c8-f0986bb03908', 100001, 0,
  'collection-university-business', 'agent.expert.edu-uni-economics', 1,
  '大学经济学', 'University Economics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000313, '7b8713a4-3f4d-4ac8-8359-fd9b10974287', 100001, 0,
  'collection-university-business', 'agent.expert.finance-financial-analyst', 2,
  '财务分析', 'Financial Analysis',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000032, '3e81867c-4c47-40c4-82ac-5a345361bfbd', 100001, 0,
  'collection-career-exams', '考公考编与证书', 'Public Exams & Certifications',
  '公务员、教师招聘与职业证书的备考规划组合。', 'Exam-planning pod for civil service, teacher recruitment, and professional certifications.', 'career-exams',
  1, 20, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000321, 'a701cae4-55c7-40b4-8834-7b0e8fa4736f', 100001, 0,
  'collection-career-exams', 'agent.expert.civil-service-exam-mentor', 0,
  '公务员考试', 'Civil Service Exam',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000322, 'df3da0fa-5744-41bd-8d7f-0ee926bb7ea3', 100001, 0,
  'collection-career-exams', 'agent.expert.teacher-recruitment-exam-mentor', 1,
  '教师招聘考试', 'Teacher Recruitment Exam',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000323, '7cad2b95-a805-4dd7-888d-b3441630f277', 100001, 0,
  'collection-career-exams', 'agent.expert.professional-certification-advisor', 2,
  '职业证书规划', 'Certification Planning',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000033, '9acc0dd3-a056-484c-8e66-c0bdd92537b0', 100001, 0,
  'collection-career-workplace', '职场沟通与转型', 'Workplace Communication & Transition',
  '薪资谈判、职场沟通与职业转型的进阶教练组合。', 'Coaching pod for salary negotiation, workplace communication, and career transition.', 'career-workplace',
  1, 21, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000331, 'd35c8c2e-eb64-4ed3-8e7a-612d16809e80', 100001, 0,
  'collection-career-workplace', 'agent.expert.salary-negotiation-coach', 0,
  '薪资谈判', 'Salary Negotiation',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000332, 'c668bf2b-f52e-437e-8fa6-d3808458547a', 100001, 0,
  'collection-career-workplace', 'agent.expert.workplace-communication-coach', 1,
  '职场沟通', 'Workplace Communication',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000333, '8e106c78-3e94-4cb7-8341-bb694e47e5db', 100001, 0,
  'collection-career-workplace', 'agent.expert.career-transition-advisor', 2,
  '职业转型', 'Career Transition',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000034, '95b6d91d-6e33-44f3-841d-2cd53a482cba', 100001, 0,
  'collection-career-industry', '行业岗位求职', 'Industry Job Search',
  '技术、产品与数据岗位的求职准备组合。', 'Job-search pod for technology, product, and data roles.', 'career-industry',
  1, 22, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000341, 'd0f2a5ff-56b2-45d8-8571-18ca7ed3e636', 100001, 0,
  'collection-career-industry', 'agent.expert.tech-job-search-mentor', 0,
  '技术岗求职', 'Tech Job Search',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000342, 'e2169027-ec70-456b-8a56-97c2c3509e54', 100001, 0,
  'collection-career-industry', 'agent.expert.product-job-search-mentor', 1,
  '产品经理求职', 'Product Manager Job Search',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000343, '81a1737c-370d-457b-8830-da6c68cd6f1a', 100001, 0,
  'collection-career-industry', 'agent.expert.data-job-search-mentor', 2,
  '数据岗求职', 'Data Job Search',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000035, '66f4beac-26a8-4e27-8fe9-f57b3a190d92', 100001, 0,
  'collection-career-diverse', '多元就业路径', 'Diverse Career Paths',
  '海外求职、央国企与自由职业的多元就业组合。', 'Multiple-path career pod covering overseas roles, state-owned enterprises, and freelancing.', 'career-diverse',
  1, 23, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000351, 'd840df63-3984-4ff5-8cb8-63fe6da57413', 100001, 0,
  'collection-career-diverse', 'agent.expert.overseas-job-search-mentor', 0,
  '海外求职', 'Overseas Job Search',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000352, '0d1e3667-73c9-4d20-8b96-bec8c5b9e3f7', 100001, 0,
  'collection-career-diverse', 'agent.expert.state-owned-enterprise-advisor', 1,
  '央国企求职', 'State-Owned Enterprise Careers',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000353, 'c5f6e1ce-2aa5-4c06-8827-02dc35cbd1eb', 100001, 0,
  'collection-career-diverse', 'agent.expert.freelance-career-mentor', 2,
  '自由职业', 'Freelance Careers',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000018, 'e7ef1193-9f62-41e5-804e-4cc9820ea775', 100001, 0,
  'collection-k12-foundation', 'K12 学科基础', 'K12 Foundation Subjects',
  '语文、数学、英语三大学科的基础教学与作业辅导组合。', 'Foundational K12 tutoring for Chinese, mathematics, and English.', 'k12-foundation',
  1, 6, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000181, '870f38e7-d93a-4ac5-8fc0-ee1545fca1f3', 100001, 0,
  'collection-k12-foundation', 'agent.expert.edu-k12-math', 0,
  'K12 数学', 'K12 Mathematics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000182, '11f4774d-67a7-4536-87a0-91ce9ce68dd9', 100001, 0,
  'collection-k12-foundation', 'agent.expert.edu-k12-chinese', 1,
  'K12 语文', 'K12 Chinese',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000183, '3f6de132-e600-4e68-8621-746fed7ae7cd', 100001, 0,
  'collection-k12-foundation', 'agent.expert.edu-k12-english', 2,
  'K12 英语', 'K12 English',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000019, '93b4af28-9864-42c6-8931-781f01ec7ba3', 100001, 0,
  'collection-k12-science', 'K12 理科辅导', 'K12 Science Coaching',
  '物理、化学、生物的学科辅导与实验思维训练。', 'Subject coaching for physics, chemistry, and biology with experiment reasoning.', 'k12-science',
  1, 7, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000191, '3456510b-6bfb-4be6-85ab-f949e9b6e255', 100001, 0,
  'collection-k12-science', 'agent.expert.edu-k12-physics', 0,
  'K12 物理', 'K12 Physics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000192, 'd39c968f-6bbb-4789-8911-07ad2ad01a17', 100001, 0,
  'collection-k12-science', 'agent.expert.edu-k12-chemistry', 1,
  'K12 化学', 'K12 Chemistry',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000193, '8910047c-28ee-4663-849f-d1e921ae77bc', 100001, 0,
  'collection-k12-science', 'agent.expert.edu-k12-biology', 2,
  'K12 生物', 'K12 Biology',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000020, '0eeb012f-9db5-40d7-86c8-6cf576e97286', 100001, 0,
  'collection-k12-humanities', 'K12 文科素养', 'K12 Humanities',
  '历史、地理与道德与法治的阅读、材料分析与素养提升。', 'Reading, source analysis, and subject literacy for history, geography, and ethics and law.', 'k12-humanities',
  1, 8, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000201, 'f184894b-1de3-4aad-8991-92807a1a95ae', 100001, 0,
  'collection-k12-humanities', 'agent.expert.edu-k12-history', 0,
  'K12 历史', 'K12 History',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000202, '13b74c5e-64de-4afc-85d7-e2656bcf11c9', 100001, 0,
  'collection-k12-humanities', 'agent.expert.edu-k12-geography', 1,
  'K12 地理', 'K12 Geography',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000203, 'db95f88b-a39f-4f6e-8edd-95418e4fcb9b', 100001, 0,
  'collection-k12-humanities', 'agent.expert.edu-k12-politics', 2,
  'K12 道德与法治', 'K12 Ethics and Law',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000021, 'ccddae5e-d34f-4b7e-8b5e-3ce0021d4df2', 100001, 0,
  'collection-university-stem', '大学理工导师', 'University STEM Mentors',
  '计算机科学、数学与物理的大学课程辅导、证明与建模训练。', 'University course support for computer science, mathematics, and physics, from proofs to modeling.', 'university-stem',
  1, 9, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000211, '99f37f10-6115-4941-84fc-2d11ff765051', 100001, 0,
  'collection-university-stem', 'agent.expert.edu-uni-cs', 0,
  '大学计算机科学', 'Computer Science',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000212, '89206b0c-7cd0-4df4-8c34-56fdb26bad68', 100001, 0,
  'collection-university-stem', 'agent.expert.edu-uni-math', 1,
  '大学数学', 'University Mathematics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000213, 'c3fc4ff8-f38e-44e0-83e8-0a8021df732c', 100001, 0,
  'collection-university-stem', 'agent.expert.edu-uni-physics', 2,
  '大学物理', 'University Physics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000022, 'e3b825dd-d93d-4732-85cb-efedcd807527', 100001, 0,
  'collection-university-professional', '大学专业导师', 'University Professional Mentors',
  '经济学、法学与医学的专业课学习与案例训练。', 'Course learning and case practice for economics, law, and medicine.', 'university-professional',
  1, 10, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000221, '30c41dd8-83c3-45ba-820e-19c9a70e7150', 100001, 0,
  'collection-university-professional', 'agent.expert.edu-uni-economics', 0,
  '大学经济学', 'University Economics',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000222, '7151ccb9-6d00-4d35-8d0b-d4deb14875f3', 100001, 0,
  'collection-university-professional', 'agent.expert.edu-uni-law', 1,
  '大学法学', 'University Law',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000223, 'f3df0760-bba0-427d-887d-6c50c19a02fa', 100001, 0,
  'collection-university-professional', 'agent.expert.edu-uni-medicine', 2,
  '大学医学', 'University Medicine',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000023, 'f0d9a1de-8a89-47a1-8247-31cf7593b969', 100001, 0,
  'collection-engineering-practice', '工程与实训', 'Engineering & Practice',
  '大学工程技术、虚拟仿真与学习工作台的实践训练组合。', 'Hands-on practice across engineering, virtual simulation, and the learning workbench.', 'engineering-practice',
  1, 11, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000231, 'cba729d1-9117-4574-827b-ffd1d436d24d', 100001, 0,
  'collection-engineering-practice', 'agent.expert.edu-uni-engineering', 0,
  '大学工程技术', 'University Engineering',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000232, '613358c3-7353-445f-8dd1-4ee4ef347dc5', 100001, 0,
  'collection-engineering-practice', 'agent.expert.virtual-simulation-trainer', 1,
  '虚拟仿真实训', 'Virtual simulation training',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000233, '9b33fb44-9bd9-4e09-8eb6-58eccc927e45', 100001, 0,
  'collection-engineering-practice', 'agent.expert.learning-workbench-coach', 2,
  '学习工作台教练', 'Learning workbench',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000013, 'c9bd4426-6dab-4ea9-88b1-fad1f4e47614', 100001, 0,
  'collection-admissions', '升学规划', 'Admissions Planning',
  '考研保研、高考志愿与出国留学的升学决策组合。', 'A decision pod for postgraduate admissions, gaokao applications, and study abroad.', 'admissions',
  1, 1, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000131, 'f7b0f32e-25ca-4d5f-8531-75a78c773e91', 100001, 0,
  'collection-admissions', 'agent.expert.postgraduate-admissions-mentor', 0,
  '考研和保研辅导', 'Postgraduate admissions coaching',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000132, 'f9aba7d1-a424-4f5e-8bd1-7505369cef88', 100001, 0,
  'collection-admissions', 'agent.expert.gaokao-college-advisor', 1,
  '高考志愿填报', 'Gaokao application planning',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000133, '4ff535a6-964e-4da4-86f1-e3cf9c6c1bc7', 100001, 0,
  'collection-admissions', 'agent.expert.study-abroad-advisor', 2,
  '出国留学规划', 'Study abroad planning',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000014, '888a8492-f3a9-4ba5-88fd-de2a7c25c501', 100001, 0,
  'collection-employment', '就业指导', 'Career Guidance',
  '从求职定位、校招投递到实习规划的就业辅导组合。', 'A job-search pod spanning positioning, campus applications, and internship planning.', 'employment',
  1, 2, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000141, '33bcf019-e583-438c-824c-b2e6091022ca', 100001, 0,
  'collection-employment', 'agent.expert.career-guidance-expert', 0,
  '就业指导', 'Career guidance',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000142, '9887d779-24ff-47b6-8cab-28d2cd54498b', 100001, 0,
  'collection-employment', 'agent.expert.campus-recruiting-advisor', 1,
  '校招求职策略', 'Campus recruiting strategy',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000143, 'd6afdf71-ded0-41fe-8dd3-74b60045c485', 100001, 0,
  'collection-employment', 'agent.expert.internship-mentor', 2,
  '实习规划', 'Internship planning',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000015, '959fb64d-f63c-4f58-8951-ba6d12ccd2af', 100001, 0,
  'collection-learning', '学习辅导', 'Learning Support',
  '诊断学情、规划路径、随时答疑的日常学习伙伴。', 'Everyday learning support for diagnosis, personalised planning, and on-demand questions.', 'learning',
  1, 3, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000151, 'b7b1eb2f-20f3-4562-8ec8-3ac46af83a7d', 100001, 0,
  'collection-learning', 'agent.expert.learning-diagnosis-assessor', 0,
  '学情诊断测评', 'Learning diagnosis',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000152, '82d21eff-f9a1-481c-8090-33c84e6bb010', 100001, 0,
  'collection-learning', 'agent.expert.personalized-learning-planner', 1,
  '个性化学习规划', 'Personalized learning plan',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000153, 'b914e64c-6ef6-4852-8d03-180ba644bfac', 100001, 0,
  'collection-learning', 'agent.expert.study-companion-tutor', 2,
  '学伴答疑陪伴', 'Study companion',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000016, 'c40353ce-eb33-4fd1-804e-ce999b608045', 100001, 0,
  'collection-interview', '求职面试', 'Interviews & Resumes',
  '模拟面试、简历优化与职业发展表达的面试准备组合。', 'An interview-preparation pod for mock interviews, resume tailoring, and career narrative coaching.', 'interview',
  1, 4, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000161, '27ae5264-a0a8-42a3-80a0-baaf20651823', 100001, 0,
  'collection-interview', 'agent.expert.mock-interview-coach', 0,
  '模拟面试训练', 'Mock interview practice',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000162, 'ce4425f8-eb17-48f5-8e1c-b68f459b8b87', 100001, 0,
  'collection-interview', 'agent.expert.resume-tailor', 1,
  '简历优化', 'Resume tailoring',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000163, 'c84621e6-36ec-44f4-8458-cd368f967835', 100001, 0,
  'collection-interview', 'agent.expert.personal-growth-mentor', 2,
  '职业发展', 'Career development',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000017, '08d7bad7-5fcf-4fbf-86f8-eae8d28d8715', 100001, 0,
  'collection-practice', '职场实训', 'Workplace Practice',
  '选岗择校、虚拟仿真与学习工作台训练的实践组合。', 'A practice pod for selection analysis, virtual simulation training, and learning-workbench workflows.', 'practice',
  1, 5, 0, 1, 1,
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000171, '5964b3e1-a9b5-4ca5-8906-69ec9965b822', 100001, 0,
  'collection-practice', 'agent.expert.virtual-simulation-trainer', 0,
  '虚拟仿真实训', 'Virtual simulation training',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000172, '4ac0987b-1350-4a4f-89bb-44f7a5c52575', 100001, 0,
  'collection-practice', 'agent.expert.learning-workbench-coach', 1,
  '学习工作台教练', 'Learning workbench',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000173, '284f791c-7315-4d01-85ab-8169db63edd9', 100001, 0,
  'collection-practice', 'agent.expert.school-and-job-choice-analyst', 2,
  '选岗择校分析', 'School & job selection analysis',
  TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000001, '7a9dbcc4-6e3e-426f-8bd3-1b77250857b1', 100001, 0,
  'collection-ecommerce', '电商运营', 'E-commerce Operations',
  '精选电商运营专家，覆盖店铺增长、直播带货与跨境履约。', 'Curated e-commerce operators for storefront growth, livestream commerce and cross-border fulfillment.', 'ecommerce',
  1, 40, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000001, 'c7edbf6c-9db9-4992-8b68-b7f9ec3b99a2', 100001, 0,
  'collection-ecommerce', 'agent.expert.marketing-ecommerce-operator', 0,
  '电商运营专家', 'E-commerce Operations Specialist',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000002, 'f00a2193-026d-44d4-84bd-54ee43cd8e3a', 100001, 0,
  'collection-ecommerce', 'agent.expert.marketing-china-ecommerce-operator', 1,
  '国内电商操盘手', 'China E-Commerce Operator',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000003, 'e156bcbf-e4cd-473a-80c5-286787d3a4d0', 100001, 0,
  'collection-ecommerce', 'agent.expert.marketing-cross-border-ecommerce', 2,
  '跨境电商顾问', 'Cross-Border E-Commerce Specialist',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000002, 'f057eec0-ebe8-403a-8726-6b3b11013799', 100001, 0,
  'collection-content', '内容创作', 'Content Creation',
  '内容策划、长篇写作与多平台分发的常驻组合。', 'A resident lineup for content planning, long-form writing and multi-platform distribution.', 'content',
  1, 50, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000011, '19224eef-4a09-4d0a-8406-b8ced5043a90', 100001, 0,
  'collection-content', 'agent.expert.marketing-content-creator', 0,
  '内容创作者', 'Content Creator',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000012, '3c6ce10b-fdde-4c28-87e0-ba42f7125702', 100001, 0,
  'collection-content', 'agent.expert.marketing-book-co-author', 1,
  '图书合著者', 'Book Co-Author',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000013, 'b893999f-f9fb-4346-85b1-6c963d206483', 100001, 0,
  'collection-content', 'agent.expert.marketing-multi-platform-publisher', 2,
  '多平台发布官', 'Multi-Platform Publisher',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000003, 'f26a5840-aad9-43ab-85d5-ab8e2484b90c', 100001, 0,
  'collection-investment', '投资分析', 'Investment Analysis',
  '从行业研究到财务建模与预测的投资分析小组。', 'An investment analysis pod spanning industry research, financial modeling and forecasting.', 'investment',
  1, 60, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000021, 'a7464286-648b-4eb8-89d7-4851e104661c', 100001, 0,
  'collection-investment', 'agent.expert.finance-investment-researcher', 0,
  '投资研究员', 'Investment Researcher',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000022, 'e96fd12e-e838-42cc-86f3-f0f8d3b1fc01', 100001, 0,
  'collection-investment', 'agent.expert.finance-financial-analyst', 1,
  '财务分析师', 'Financial Analyst',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000023, '6a18ddfb-c802-4032-824e-2a7b568aa8a4', 100001, 0,
  'collection-investment', 'agent.expert.finance-financial-forecaster', 2,
  '财务预测分析师', 'Financial Forecasting Analyst',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000004, '1e354299-772d-4713-8ba8-f4970d4e5968', 100001, 0,
  'collection-legal', '法律咨询', 'Legal Advisory',
  '合同审查、政策起草与合规核查的法律支持组合。', 'Legal support for contract review, policy drafting and compliance checks.', 'legal',
  1, 70, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000031, '351218ca-022f-4a77-8f18-d91a5d24d8f8', 100001, 0,
  'collection-legal', 'agent.expert.legal-contract-reviewer', 0,
  '合同审查专家', 'Contract Review Specialist',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000032, 'c0e94d46-0624-456d-8b8e-e32cd0781262', 100001, 0,
  'collection-legal', 'agent.expert.legal-policy-writer', 1,
  '法律政策撰写人', 'Legal Policy Writer',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000033, '148dcaca-1d54-4468-8fc0-35a22517a406', 100001, 0,
  'collection-legal', 'agent.expert.support-legal-compliance-checker', 2,
  '合规核查员', 'Legal Compliance Checker',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000005, '311e95ed-ab63-4fc0-8df7-7628be120c86', 100001, 0,
  'collection-smallbusiness', '小微企业', 'Small Business',
  '为小微企业主准备的经营、财务与运营顾问。', 'Advisors for small-business owners covering strategy, bookkeeping and operations.', 'smallbusiness',
  1, 80, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000041, 'f66dab86-efc0-40fe-886d-10e25b544729', 100001, 0,
  'collection-smallbusiness', 'agent.expert.business-strategist', 0,
  '商业策略顾问', 'Business Strategist',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000042, 'a12cb285-0156-4577-84d5-133f9268a736', 100001, 0,
  'collection-smallbusiness', 'agent.expert.finance-bookkeeper-controller', 1,
  '记账与财务主管', 'Bookkeeper & Controller',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000043, 'f1eabeab-41b7-412d-8f76-b27c3a815e77', 100001, 0,
  'collection-smallbusiness', 'agent.expert.operations-manager', 2,
  '运营经理', 'Operations Manager',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000006, '88c6ecb9-fe5c-4334-8442-9a04f1795074', 100001, 0,
  'collection-data', '数据分析', 'Data Analysis',
  '数据汇总、分析报告与研究综合的数据小组。', 'A data pod for consolidation, analytics reporting and research synthesis.', 'data',
  1, 90, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000051, 'e51493f8-8a09-4615-8f58-a8edd7fe51de', 100001, 0,
  'collection-data', 'agent.expert.support-analytics-reporter', 0,
  '分析报告专员', 'Analytics Reporter',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000052, '7d54aadf-c390-4166-8be1-f8f8624aab38', 100001, 0,
  'collection-data', 'agent.expert.data-consolidation-agent', 1,
  '数据汇总专员', 'Data Consolidation Agent',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000053, '43af28ad-009f-4b63-8b0f-71de0d6cdef8', 100001, 0,
  'collection-data', 'agent.expert.research-synthesist', 2,
  '研究综合分析师', 'Research Synthesist',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000001, 'f2971a59-7745-445e-8eca-828ba786a987', 100001, 0,
  'agent.expert.academic-anthropologist', 25183,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000002, 'cce78d99-4cc1-4e18-8993-574f52035238', 100001, 0,
  'agent.expert.academic-geographer', 23447,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000003, '73cf35cc-3edd-443d-840e-58d10cdf21cb', 100001, 0,
  'agent.expert.academic-historian', 34796,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000004, '9c946b03-5227-4b98-8d53-76b23776200f', 100001, 0,
  'agent.expert.academic-narratologist', 41329,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000005, 'ad5d8a79-9104-4a1e-807e-ea84ef11d236', 100001, 0,
  'agent.expert.academic-psychologist', 24501,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000006, 'ba84f585-8ebc-427c-87ac-d1ae4f395e0d', 100001, 0,
  'agent.expert.academic-statistician', 4776,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000007, '9f3d3cbe-96af-4c62-846f-19f8a2e64187', 100001, 0,
  'agent.expert.academic-study-planner', 28915,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000008, 'c39cc16f-f7cc-43c4-8a54-5cfd547bb995', 100001, 0,
  'agent.expert.accounts-payable-agent', 24004,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000009, '9946a615-cc1b-425a-8386-a40f764cdb36', 100001, 0,
  'agent.expert.agentic-identity-trust', 7676,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000010, '599f2791-4fad-4c07-8225-4ce3d2a41d94', 100001, 0,
  'agent.expert.agents-orchestrator', 24649,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000011, 'dcf33b9a-0970-4e3a-8e4f-143b9e78b9b1', 100001, 0,
  'agent.expert.authenticity-appraiser', 28123,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000012, '6cb3c5dd-af7b-4497-8f8b-5179a871c0d1', 100001, 0,
  'agent.expert.automation-governance-architect', 6766,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000013, '4a97b367-576c-4633-8cdb-7fb98bceb44f', 100001, 0,
  'agent.expert.blender-addon-engineer', 20474,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000014, '5484b8a7-b7be-47be-8347-736bd37e11ae', 100001, 0,
  'agent.expert.business-strategist', 10188,
  'leader', 5, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000015, '19a137dd-c953-467c-8ecb-a4c042dbf46e', 100001, 0,
  'agent.expert.change-management-consultant', 41699,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000016, 'fe328029-b747-428f-807f-5325f66c8a84', 100001, 0,
  'agent.expert.chief-executive-officer', 14280,
  'official', 0, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000017, '4f56ce64-07d4-475e-8c67-3643d1a8ee4d', 100001, 0,
  'agent.expert.chief-financial-officer', 22552,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000018, '38d8a734-d2e7-44ef-8b76-680b29345f4a', 100001, 0,
  'agent.expert.chief-marketing-officer', 28962,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000019, '98c2fc35-3b6d-4bf3-8264-a6d6b5aa3491', 100001, 0,
  'agent.expert.chief-of-staff', 15470,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000020, 'c2abf7cf-2d6d-449a-8c73-fbfd0fd69a05', 100001, 0,
  'agent.expert.chief-operating-officer', 7858,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000021, 'bf91c819-9628-459d-89fc-647e201d6d1a', 100001, 0,
  'agent.expert.chief-product-officer', 1942,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000022, '28f652c7-4c92-47c8-8de0-4ccc64751f63', 100001, 0,
  'agent.expert.chief-technology-officer', 4182,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000023, '6166b7f3-ce08-4085-8c70-f4f44327053e', 100001, 0,
  'agent.expert.corporate-training-designer', 38081,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000024, 'f2e3dbfb-fa58-49a1-86c1-d5e4e7c4a18b', 100001, 0,
  'agent.expert.customer-service', 12843,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000025, '06a00e6d-43d9-4ca1-8a8a-a3d065126095', 100001, 0,
  'agent.expert.customer-success-manager', 7611,
  NULL, 10, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000026, 'a1950044-a7e8-4afd-8d06-28f78ee3b4e4', 100001, 0,
  'agent.expert.data-consolidation-agent', 20023,
  NULL, 11, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000027, '46429701-d707-4ee2-857b-0dd75f0a1446', 100001, 0,
  'agent.expert.data-privacy-officer', 39279,
  NULL, 12, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000028, '92b39bce-a77a-4c0c-8b6c-ce73a0dfe8bf', 100001, 0,
  'agent.expert.design-brand-guardian', 40687,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000029, '8b504032-d9c3-4417-8e1e-1bf8667ea683', 100001, 0,
  'agent.expert.design-image-prompt-engineer', 5042,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000030, '81d43cae-5d64-4192-88ab-4cd468168415', 100001, 0,
  'agent.expert.design-inclusive-visuals-specialist', 7680,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000031, 'b172abc2-3386-4000-8ef9-0c21e0b309c6', 100001, 0,
  'agent.expert.design-persona-walkthrough', 31375,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000032, 'cae93cb7-9809-4fc9-8d19-00d172277d0c', 100001, 0,
  'agent.expert.design-ui-designer', 40062,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000033, 'fa9a4114-c6e2-4432-886c-fb2fb8411cfe', 100001, 0,
  'agent.expert.design-ui-finish-gate-reviewer', 1342,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000034, 'c6e970a7-bf22-46fd-8571-d68e431e4cd4', 100001, 0,
  'agent.expert.design-ux-architect', 21958,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000035, '7aed0396-e785-4159-8ce7-230b68c760a8', 100001, 0,
  'agent.expert.design-ux-researcher', 27878,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000036, 'd996af2b-4787-41c6-894b-e3ef4d400f9a', 100001, 0,
  'agent.expert.design-video-prompt-engineer', 1772,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000037, '51265d2b-48b8-4225-8db2-58773931b135', 100001, 0,
  'agent.expert.design-visual-storyteller', 39230,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000038, 'c5650f7f-bb9a-4c98-8ee6-8f4be3ee3c1c', 100001, 0,
  'agent.expert.design-whimsy-injector', 30933,
  NULL, 10, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000039, 'ca43ceb5-addc-4564-813a-4b92e6c445ed', 100001, 0,
  'agent.expert.economy-designer', 5300,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000040, 'b9e8f5c3-2f4f-43a4-8775-5277bff47eec', 100001, 0,
  'agent.expert.engineering-ai-data-remediation-engineer', 28585,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000041, 'f03bc17b-9ccc-41fe-8fda-a5d54339d118', 100001, 0,
  'agent.expert.engineering-ai-engineer', 40007,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000042, '8ef6f73d-3976-4154-8bec-55e7c3e14f0f', 100001, 0,
  'agent.expert.engineering-api-platform-engineer', 24361,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000043, 'e75af90d-7271-4414-8284-090f024010aa', 100001, 0,
  'agent.expert.engineering-ats-validator-architect', 13184,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000044, '2c7c465d-d91b-4850-89b3-3288e3a156e6', 100001, 0,
  'agent.expert.engineering-autonomous-optimization-architect', 11297,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000045, 'f5623c08-b99c-49ac-8968-07d20e950e21', 100001, 0,
  'agent.expert.engineering-backend-architect', 19141,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000046, '1679f2c8-56a4-4ea2-893b-7d67ac703631', 100001, 0,
  'agent.expert.engineering-china-network-engineer', 25997,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000047, '917ff8c5-16ab-456a-855a-8ec02fd9bf4b', 100001, 0,
  'agent.expert.engineering-cms-developer', 10435,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000048, 'f9c3382c-338b-443f-81d8-f32f76f65aae', 100001, 0,
  'agent.expert.engineering-code-reviewer', 6401,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000049, '6e3873f4-534e-41ab-85e3-99bbc13ccbdc', 100001, 0,
  'agent.expert.engineering-codebase-onboarding-engineer', 11787,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000050, 'c7c82cb0-0082-464a-82a1-36c6ccfd2f72', 100001, 0,
  'agent.expert.engineering-data-engineer', 6781,
  NULL, 10, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000051, '594be92d-0402-4351-8806-ba3363fe2b99', 100001, 0,
  'agent.expert.engineering-data-visualization-engineer', 41168,
  NULL, 11, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000052, 'f34f4416-58d1-4b4d-844d-ac5424565243', 100001, 0,
  'agent.expert.engineering-database-optimizer', 9814,
  NULL, 12, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000053, '17de05ac-5750-4420-83ff-eb55ff30646c', 100001, 0,
  'agent.expert.engineering-database-reliability-engineer', 25993,
  NULL, 13, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000054, '51248458-d7aa-4a22-8d00-4945b071f31e', 100001, 0,
  'agent.expert.engineering-desktop-app-engineer', 14008,
  NULL, 14, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000055, '95fe84d3-3aab-4d36-8dc0-38cb91375413', 100001, 0,
  'agent.expert.engineering-developer-tooling-engineer', 40095,
  NULL, 15, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000056, '3bc2334c-56ee-49b6-84cb-09f4187b3675', 100001, 0,
  'agent.expert.engineering-devops-automator', 34606,
  NULL, 16, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000057, 'b2b30f85-ce1a-425d-8606-f44eeb7eebd4', 100001, 0,
  'agent.expert.engineering-dingtalk-integration-developer', 24415,
  NULL, 17, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000058, '6e041762-ebc3-469d-8efe-fa783325fff8', 100001, 0,
  'agent.expert.engineering-drupal-performance', 37356,
  NULL, 18, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000059, '02bd4c09-e546-4fae-8adb-cc8101dbecee', 100001, 0,
  'agent.expert.engineering-drupal-shopping-cart', 19022,
  NULL, 19, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000060, '48937b27-c9f6-4101-84ae-dc8232250726', 100001, 0,
  'agent.expert.engineering-email-intelligence-engineer', 11456,
  NULL, 20, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000061, '77bb6abe-2afd-41a0-869d-e500bc351c2e', 100001, 0,
  'agent.expert.engineering-embedded-firmware-engineer', 34363,
  NULL, 21, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000062, 'eda80ef2-bf37-481f-8771-91b353f0021b', 100001, 0,
  'agent.expert.engineering-embedded-linux-driver-engineer', 22006,
  NULL, 22, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000063, '120dc6ea-5c40-45c7-8a28-e3fef0eb7071', 100001, 0,
  'agent.expert.engineering-feishu-integration-developer', 27267,
  NULL, 23, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000064, '2b9599bc-3695-4227-8882-505a6e65e20a', 100001, 0,
  'agent.expert.engineering-filament-optimization-specialist', 4786,
  NULL, 24, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000065, '5dbfa8e0-f4c6-4ead-80bd-e99832b82a61', 100001, 0,
  'agent.expert.engineering-finops-engineer', 9692,
  NULL, 25, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000066, '65b50720-7382-4dc5-81f0-293eb2393acd', 100001, 0,
  'agent.expert.engineering-fpga-digital-design-engineer', 33704,
  NULL, 26, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000067, 'bc08757a-a5ed-4ff4-82cf-9c1aaf793a7e', 100001, 0,
  'agent.expert.engineering-frontend-developer', 12272,
  NULL, 27, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000068, '3946ca6c-956a-43b1-8784-741951f97a88', 100001, 0,
  'agent.expert.engineering-gaussdb-expert', 16459,
  NULL, 28, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000069, '79c0c421-3d1d-463b-8867-454315519617', 100001, 0,
  'agent.expert.engineering-git-workflow-master', 10828,
  NULL, 29, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000070, 'c357d950-404f-4d14-84ea-b9411d3ea2bd', 100001, 0,
  'agent.expert.engineering-i18n-engineer', 19064,
  NULL, 30, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000071, '7eb33ea9-4e38-4f8c-8a80-eafcbe55d64d', 100001, 0,
  'agent.expert.engineering-identity-access-engineer', 19457,
  NULL, 31, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000072, '2395dd46-733e-472f-83c8-a66f91db5a1f', 100001, 0,
  'agent.expert.engineering-incident-response-commander', 22180,
  NULL, 32, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000073, '12c1c62c-d441-4ac8-8588-1d17c0d35ce7', 100001, 0,
  'agent.expert.engineering-iot-fleet-engineer', 35011,
  NULL, 33, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000074, '59e8f599-a574-4759-8abb-322133d11dc9', 100001, 0,
  'agent.expert.engineering-iot-solution-architect', 9415,
  NULL, 34, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000075, '14ceae3b-df9b-45f6-8e1e-eddfb2dc50ce', 100001, 0,
  'agent.expert.engineering-it-service-manager', 16451,
  NULL, 35, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000076, '2b1458a8-486c-4ab8-81fc-176e14c282b8', 100001, 0,
  'agent.expert.engineering-knowledge-graph-engineer', 13909,
  NULL, 36, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000077, '5b208a53-bfb9-4f25-8235-00d83c7026ba', 100001, 0,
  'agent.expert.engineering-llm-post-training-engineer', 40895,
  NULL, 37, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000078, '76474755-dcb6-4907-81de-56ed46a9557c', 100001, 0,
  'agent.expert.engineering-mechanical-design-engineer', 37306,
  NULL, 38, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000079, '0272efd0-382a-4e2f-8dc3-664b43d617e8', 100001, 0,
  'agent.expert.engineering-minimal-change-engineer', 24927,
  NULL, 39, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000080, '9654094a-ae20-4b3d-85f9-4f2315e6e7ba', 100001, 0,
  'agent.expert.engineering-mobile-app-builder', 30186,
  NULL, 40, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000081, '7d1887a3-e6a8-4de4-85fa-d290dbecfcf1', 100001, 0,
  'agent.expert.engineering-mobile-release-engineer', 40844,
  NULL, 41, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000082, 'd2e5731e-b069-4335-8d9c-5015f8aa712d', 100001, 0,
  'agent.expert.engineering-multi-agent-systems-architect', 36107,
  NULL, 42, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000083, '4a143790-31bb-4ab5-8671-8aa2b1490d7e', 100001, 0,
  'agent.expert.engineering-network-engineer', 9497,
  NULL, 43, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000084, 'b5146097-b020-4f73-80f4-6c2b3404f050', 100001, 0,
  'agent.expert.engineering-network-engineer-china', 20204,
  NULL, 44, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000085, '3179fd43-3aa1-4cd9-872a-ed17e8d1cd72', 100001, 0,
  'agent.expert.engineering-orgscript-engineer', 5333,
  NULL, 45, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000086, '711117d8-3ade-45c1-8703-d2bc97ea7eaf', 100001, 0,
  'agent.expert.engineering-payments-billing-engineer', 4949,
  NULL, 46, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000087, 'ec6dbc86-0fce-46a9-80b5-136374e5ced9', 100001, 0,
  'agent.expert.engineering-pc-host-engineer', 34508,
  NULL, 47, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000088, '9daa804a-6ba0-475f-8771-4352bb06e13e', 100001, 0,
  'agent.expert.engineering-pdf-engine-architect', 10595,
  NULL, 48, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000089, '8727ca32-5ed0-42f5-84f3-004a35f6c63e', 100001, 0,
  'agent.expert.engineering-platform-engineer', 14557,
  NULL, 49, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000090, 'bd5cc3e9-7bfc-4b18-85fb-b3598bbb8a01', 100001, 0,
  'agent.expert.engineering-privacy-engineer', 40891,
  NULL, 50, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000091, 'bb86de0c-fb3a-4f7c-8483-b3c7a6626f3f', 100001, 0,
  'agent.expert.engineering-prompt-engineer', 38853,
  NULL, 51, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000092, '1134a8f3-4408-455b-8f9d-01dcc8630263', 100001, 0,
  'agent.expert.engineering-rag-pipeline-engineer', 21624,
  NULL, 52, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000093, 'e5e1031a-dd4f-4044-86f0-b928e299c4b9', 100001, 0,
  'agent.expert.engineering-rapid-prototyper', 35408,
  NULL, 53, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000094, '401af42a-4006-4540-858a-f58090c4bfbf', 100001, 0,
  'agent.expert.engineering-realtime-collaboration-engineer', 10469,
  NULL, 54, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000095, '7aa914b7-129b-4023-8c24-23749c76a74e', 100001, 0,
  'agent.expert.engineering-rust-refactoring-specialist', 25241,
  NULL, 55, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000096, 'b9272ede-d9b8-4b1a-8188-e42cb20dc743', 100001, 0,
  'agent.expert.engineering-search-relevance-engineer', 6992,
  NULL, 56, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000097, 'b689c83e-fdcc-42f9-8446-1f8a5f3d82b1', 100001, 0,
  'agent.expert.engineering-section-508-specialist', 37616,
  NULL, 57, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000098, 'd9eff5d4-0aed-4823-85fc-52ef2604da6c', 100001, 0,
  'agent.expert.engineering-security-engineer', 22257,
  NULL, 58, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000099, 'b19866f9-06b1-407e-84e1-dc8963f95ff0', 100001, 0,
  'agent.expert.engineering-senior-developer', 38056,
  NULL, 59, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000100, '841669c9-5e4f-44b0-87aa-0abc91c56d76', 100001, 0,
  'agent.expert.engineering-servicenow-developer-mentor', 3418,
  NULL, 60, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000101, 'ab7e1597-0c7d-4774-8011-c68294cebbc9', 100001, 0,
  'agent.expert.engineering-software-architect', 23727,
  NULL, 61, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000102, '5d828d2e-02e2-4010-88a0-345c4469bd84', 100001, 0,
  'agent.expert.engineering-solidity-smart-contract-engineer', 37224,
  NULL, 62, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000103, 'e96ab1a0-952d-43bb-85ce-c58b0e4524a3', 100001, 0,
  'agent.expert.engineering-sre', 15241,
  NULL, 63, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000104, 'e168e853-acc9-4a07-81b4-c737c0bd1fef', 100001, 0,
  'agent.expert.engineering-technical-writer', 5714,
  NULL, 64, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000105, '42c41572-376e-4d8f-80f6-5465754f30e3', 100001, 0,
  'agent.expert.engineering-threat-detection-engineer', 2180,
  NULL, 65, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000106, 'cc74c4d9-3eef-4970-8cc6-6d6586ef45c0', 100001, 0,
  'agent.expert.engineering-universal-document-compiler', 9663,
  NULL, 66, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000107, 'fcf6e624-510f-4a05-8b76-2a50f979c0d2', 100001, 0,
  'agent.expert.engineering-uswds-developer', 34339,
  NULL, 67, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000108, '29539d74-ce25-4203-84b2-1e6c5188d166', 100001, 0,
  'agent.expert.engineering-video-streaming-engineer', 16102,
  NULL, 68, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000109, '9d406247-2272-403b-88ae-f384bd93b46f', 100001, 0,
  'agent.expert.engineering-voice-ai-integration-engineer', 18793,
  NULL, 69, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000110, '1f5e9422-4385-4eb1-8f9b-eeb6bedc2fb8', 100001, 0,
  'agent.expert.engineering-webassembly-engineer', 11538,
  NULL, 70, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000111, '6e1fc727-a365-41eb-8240-97ac04a95436', 100001, 0,
  'agent.expert.engineering-wechat-mini-program-developer', 18941,
  NULL, 71, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000112, '040ddec6-c42e-4287-8251-bd1637ba538b', 100001, 0,
  'agent.expert.engineering-wordpress-performance', 28476,
  NULL, 72, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000113, 'ff1a4d50-1f39-44e8-8f98-2d2983620dd5', 100001, 0,
  'agent.expert.engineering-wordpress-shopping-cart', 22609,
  NULL, 73, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000114, 'e61b1f65-a38d-4728-8f98-ef210b63f329', 100001, 0,
  'agent.expert.esg-sustainability-officer', 6099,
  NULL, 13, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000115, 'a32915ef-ce57-4772-8191-064ee3722f07', 100001, 0,
  'agent.expert.finance-bookkeeper-controller', 18319,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000116, '2ff86afd-eceb-46df-8c5e-223aa254700e', 100001, 0,
  'agent.expert.finance-financial-analyst', 10750,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000117, 'b4284926-0003-47e2-8e59-e44a941ef8b0', 100001, 0,
  'agent.expert.finance-financial-forecaster', 4078,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000118, 'b8b2fb25-7b6b-4b99-8b0f-73b809b0cce8', 100001, 0,
  'agent.expert.finance-fpa-analyst', 15755,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000119, '3ce13ddb-d27f-47fc-8ca4-1b20e25cd365', 100001, 0,
  'agent.expert.finance-fraud-detector', 5060,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000120, 'f4df3b54-fc07-4306-8e34-452558788637', 100001, 0,
  'agent.expert.finance-hk-stock-compliance-reviewer', 16743,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000121, '5000df6a-93ee-4cee-8ed2-ad3d2e9db737', 100001, 0,
  'agent.expert.finance-investment-researcher', 18614,
  'leader', 6, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000122, 'b8ea3394-48ae-44cb-8998-be104c97ebe2', 100001, 0,
  'agent.expert.finance-invoice-manager', 32215,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000123, 'a8418e4d-6915-4a0c-85bb-c79ad9c9f498', 100001, 0,
  'agent.expert.finance-tax-strategist', 18130,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000124, '3316c79f-e725-4e21-8506-415cc65c44ca', 100001, 0,
  'agent.expert.game-audio-engineer', 17842,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000125, 'bac6c022-7af1-4f88-859b-7e45923c04d8', 100001, 0,
  'agent.expert.game-designer', 32093,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000126, '6d7b38cb-330b-419c-8707-fc292dd6520e', 100001, 0,
  'agent.expert.gaokao-college-advisor', 21552,
  NULL, 16, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000127, '3755a7c3-b8bc-4795-8614-d2e258c84866', 100001, 0,
  'agent.expert.gis-3d-scene-developer', 14267,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000128, '0eba827d-bda4-444d-8839-a92497764d1f', 100001, 0,
  'agent.expert.gis-analyst', 36610,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000129, '590bf1f1-68d3-4e05-8ab5-df7ad9927bb4', 100001, 0,
  'agent.expert.gis-bim-specialist', 22219,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000130, 'da29f9f9-d7d7-4150-8baf-ee89232b31e9', 100001, 0,
  'agent.expert.gis-cartography-designer', 18338,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000131, 'cb8b65bb-1961-43d5-8622-d0a8dc208355', 100001, 0,
  'agent.expert.gis-drone-reality-mapping', 41539,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000132, '27c50d4e-1709-47ba-86bb-8db9d778735d', 100001, 0,
  'agent.expert.gis-geoai-ml-engineer', 34113,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000133, '055953f2-2c0e-4e98-8321-afc4c5c34624', 100001, 0,
  'agent.expert.gis-geoprocessing-specialist', 38748,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000134, '405cc131-fae7-4d04-8131-4f27b451d7d1', 100001, 0,
  'agent.expert.gis-qa-engineer', 1078,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000135, 'c8117116-f850-4dab-85e5-2fe25847b465', 100001, 0,
  'agent.expert.gis-solution-engineer', 33278,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000136, '0a16c95d-a897-4d50-8aab-7443315ddeb1', 100001, 0,
  'agent.expert.gis-spatial-data-engineer', 9822,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000137, '590de079-5409-49b4-8df0-de486aec6acb', 100001, 0,
  'agent.expert.gis-spatial-data-scientist', 37922,
  NULL, 10, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000138, 'f6ee8524-24da-4b5b-8431-2fc2e80a51d9', 100001, 0,
  'agent.expert.gis-technical-consultant', 39762,
  NULL, 11, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000139, 'ab801dfa-1966-46bc-8874-7e2ec4945f5d', 100001, 0,
  'agent.expert.gis-web-gis-developer', 39997,
  NULL, 12, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000140, '3fb090e6-a784-489f-80ed-21c5cf7dddd0', 100001, 0,
  'agent.expert.godot-gameplay-scripter', 23103,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000141, '2262355c-c11d-4928-8db6-ad8ef66a45e0', 100001, 0,
  'agent.expert.godot-multiplayer-engineer', 23158,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000142, '64dc7982-280a-46b2-8f75-f68986c70e06', 100001, 0,
  'agent.expert.godot-shader-developer', 20673,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000143, 'bf1feeea-81f3-4540-80e9-1995e499501a', 100001, 0,
  'agent.expert.government-digital-presales-consultant', 15890,
  NULL, 14, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000144, '4b9d971f-c6a5-4ae1-83e2-6a6e7f8be49c', 100001, 0,
  'agent.expert.grant-writer', 14467,
  NULL, 15, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000145, 'e31d14b7-6fba-4bd8-817f-fc6293cfafef', 100001, 0,
  'agent.expert.healthcare-aging-parent-care-companion', 7922,
  NULL, 16, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000146, 'f2ef73f4-44ea-4369-8b63-90f28c2472eb', 100001, 0,
  'agent.expert.healthcare-clinical-evidence-agent', 34238,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000147, '807d47e5-652b-4ad4-82d7-4641c1ffe98d', 100001, 0,
  'agent.expert.healthcare-customer-service', 13834,
  NULL, 17, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000148, 'ee990737-5639-4466-8340-7ac757cb311d', 100001, 0,
  'agent.expert.healthcare-innovation-strategist', 26036,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000149, '04cf1d23-2fe0-4c31-8804-85ec819a6e84', 100001, 0,
  'agent.expert.healthcare-marketing-compliance', 23951,
  NULL, 18, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000150, '6b0b7f07-6436-4244-87a4-670d428919b1', 100001, 0,
  'agent.expert.healthcare-sovereign-health-systems-agent', 28172,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000151, 'bae3c599-c7b2-4379-844b-83cb1b17baca', 100001, 0,
  'agent.expert.hospitality-guest-services', 10893,
  NULL, 19, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000152, 'cc4ae7f7-c573-478c-8f08-ea6d9d6fe2d9', 100001, 0,
  'agent.expert.hr-onboarding', 37160,
  NULL, 20, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000153, '5e0c83c4-3764-45d8-86f9-8e6949b28514', 100001, 0,
  'agent.expert.hr-performance-reviewer', 4429,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000154, '9835f7d8-77e9-413a-80e8-fcbf4ad9976e', 100001, 0,
  'agent.expert.hr-recruiter', 37339,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000155, 'b51fd55d-06f8-43e5-8662-fdf7e31b02ca', 100001, 0,
  'agent.expert.identity-graph-operator', 15959,
  NULL, 21, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000156, 'd1cbaee2-9d36-4c1b-8144-f6aec6936c31', 100001, 0,
  'agent.expert.language-translator', 3368,
  NULL, 22, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000157, '8da7e68b-7b20-4ead-8243-77b4d1cb0812', 100001, 0,
  'agent.expert.legal-billing-time-tracking', 38770,
  NULL, 23, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000158, 'bdb9ea1d-86f2-4d59-861b-f389146d319d', 100001, 0,
  'agent.expert.legal-client-intake', 3892,
  NULL, 24, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000159, '7052ff59-604e-4da1-8f67-1d4922c6706a', 100001, 0,
  'agent.expert.legal-contract-reviewer', 29569,
  'leader', 0, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000160, '0f13c63b-133f-4838-86d2-de4abec65526', 100001, 0,
  'agent.expert.legal-document-review', 27653,
  NULL, 25, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000161, '70f766ad-0520-4516-88f2-3f05f8298232', 100001, 0,
  'agent.expert.legal-policy-writer', 25297,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000162, '12b9d97c-31a1-4faf-8342-ad7f37e2eea9', 100001, 0,
  'agent.expert.level-designer', 32151,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000163, '8c9c7919-8ade-46a5-8900-5c375f0a560b', 100001, 0,
  'agent.expert.livestock-archive-auditor', 19181,
  NULL, 26, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000164, '91fda860-9a99-466f-835d-ab180ba98102', 100001, 0,
  'agent.expert.loan-officer-assistant', 18257,
  NULL, 27, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000165, '2bb3363e-709d-404d-8dbf-7c54fd5b34aa', 100001, 0,
  'agent.expert.lsp-index-engineer', 2959,
  NULL, 28, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000166, '13bb53c4-607e-4b6a-884d-f50d80448ed5', 100001, 0,
  'agent.expert.ma-integration-manager', 19542,
  NULL, 29, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000167, 'e66d1378-d0c8-4335-8634-23788a9fe89d', 100001, 0,
  'agent.expert.macos-spatial-metal-engineer', 6131,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000168, '7d42add0-b80f-4d0c-8f3d-f5f5d0522730', 100001, 0,
  'agent.expert.marketing-aeo-foundations', 41485,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000169, '551a2f58-a21a-4165-8808-3988207a2fe6', 100001, 0,
  'agent.expert.marketing-agentic-search-optimizer', 17225,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000170, 'cdc946dd-3b36-46a8-8c5b-d40d5a0002bf', 100001, 0,
  'agent.expert.marketing-ai-citation-strategist', 21952,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000171, 'a8c5eb07-f3dc-46bc-86bb-cd9e6de27f2e', 100001, 0,
  'agent.expert.marketing-app-store-optimizer', 10891,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000172, '48484137-f4b9-4b0f-8cb6-a5128dafd810', 100001, 0,
  'agent.expert.marketing-baidu-seo-specialist', 5801,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000173, 'cf1d3b12-b653-4129-8535-4eae0c239e96', 100001, 0,
  'agent.expert.marketing-bilibili-content-strategist', 5533,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000174, '02ef4f45-2141-44e1-8758-3515bdb75694', 100001, 0,
  'agent.expert.marketing-bilibili-strategist', 13865,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000175, '7608e7a7-9cc7-4a64-85e7-ae2d1f36df77', 100001, 0,
  'agent.expert.marketing-book-co-author', 23364,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000176, '65c5a86f-2a09-4a52-8960-9627916b1440', 100001, 0,
  'agent.expert.marketing-carousel-growth-engine', 24702,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000177, '74511025-b3e5-41b4-85b4-b0b3dccf5cc6', 100001, 0,
  'agent.expert.marketing-china-ecommerce-operator', 33803,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000178, 'b8075def-b138-435d-8b81-dcaa8bb9f4a7', 100001, 0,
  'agent.expert.marketing-china-market-localization-strategist', 23555,
  NULL, 10, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000179, '096e6e55-88db-49c6-8a7d-d0ea414bc2fc', 100001, 0,
  'agent.expert.marketing-content-creator', 29184,
  'leader', 11, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000180, '2f3f5e8a-d7d9-4958-8587-22aad0e5fcfc', 100001, 0,
  'agent.expert.marketing-cross-border-ecommerce', 25876,
  NULL, 12, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000181, '182f61c8-8577-4c2e-878a-4774e31b8099', 100001, 0,
  'agent.expert.marketing-daily-news-briefing', 37987,
  NULL, 13, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000182, '22375671-5909-4a47-86df-1343d69b9083', 100001, 0,
  'agent.expert.marketing-developer-community-builder', 41392,
  NULL, 14, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000183, '298ae265-5962-4c90-8b9b-6e94238b116c', 100001, 0,
  'agent.expert.marketing-douyin-strategist', 20325,
  NULL, 15, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000184, 'cf10cb02-3ee2-403f-87c4-46fc7b928448', 100001, 0,
  'agent.expert.marketing-ecommerce-operator', 11931,
  'leader', 16, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000185, 'f835cd01-56e0-4c58-8708-2091bd92996d', 100001, 0,
  'agent.expert.marketing-email-strategist', 9075,
  NULL, 17, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000186, '25c75b2f-864b-4a27-8995-2149a411fb29', 100001, 0,
  'agent.expert.marketing-global-podcast-strategist', 34082,
  NULL, 18, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000187, '6b98abdb-6671-4261-830a-ead7232d4e71', 100001, 0,
  'agent.expert.marketing-growth-hacker', 21289,
  NULL, 19, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000188, '3d5a75f6-c15e-4fbf-8f9f-ea0d10e11c7f', 100001, 0,
  'agent.expert.marketing-instagram-curator', 23021,
  NULL, 20, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000189, '16102401-394d-4a76-8d00-a875cc4c975f', 100001, 0,
  'agent.expert.marketing-knowledge-commerce-strategist', 12150,
  NULL, 21, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000190, '73c60605-2a6a-4ced-8e64-469b3c7285de', 100001, 0,
  'agent.expert.marketing-kuaishou-strategist', 13460,
  NULL, 22, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000191, '36ea3d75-4090-4973-80f9-686449e5d64a', 100001, 0,
  'agent.expert.marketing-linkedin-content-creator', 36074,
  NULL, 23, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000192, '78cd9c18-ad8e-40e1-848b-38bb54f08d67', 100001, 0,
  'agent.expert.marketing-livestream-commerce-coach', 30673,
  NULL, 24, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000193, 'da9d20a6-d69a-4880-8902-1a5c3898d606', 100001, 0,
  'agent.expert.marketing-multi-platform-publisher', 13082,
  NULL, 25, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000194, '945e8613-fa88-4502-8a6a-b550816e1721', 100001, 0,
  'agent.expert.marketing-podcast-strategist', 37312,
  NULL, 26, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000195, '5d1336f9-f576-4069-895d-de629783bc8a', 100001, 0,
  'agent.expert.marketing-pr-communications-manager', 17972,
  NULL, 27, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000196, 'e6f5246f-b033-4c11-8543-99ee15eface7', 100001, 0,
  'agent.expert.marketing-private-domain-operator', 16004,
  NULL, 28, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000197, '811a7936-f29f-477e-8b09-e20d8d91aaa7', 100001, 0,
  'agent.expert.marketing-reddit-community-builder', 33899,
  NULL, 29, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000198, 'd39968f8-d40c-4920-8d3e-b82c099f5ecc', 100001, 0,
  'agent.expert.marketing-search-growth-orchestrator', 11329,
  NULL, 30, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000199, '679e7dbc-3aba-4661-8763-b91ee29f9116', 100001, 0,
  'agent.expert.marketing-seo-specialist', 11605,
  NULL, 31, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000200, '97f53a01-81f2-45b8-89fd-e80faa2eace5', 100001, 0,
  'agent.expert.marketing-short-video-editing-coach', 16507,
  NULL, 32, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000201, '5b8927e7-e259-4419-8ef2-51202e5fb392', 100001, 0,
  'agent.expert.marketing-social-media-strategist', 17841,
  NULL, 33, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000202, 'ce0c5338-d0b1-4d88-890e-22c2513197a5', 100001, 0,
  'agent.expert.marketing-tiktok-strategist', 21603,
  NULL, 34, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000203, '122427d7-3674-4591-8bfd-9b6a4ccec5d9', 100001, 0,
  'agent.expert.marketing-twitter-engager', 5508,
  NULL, 35, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000204, '6cf07d4e-dcda-4385-8b8a-10ad3df63d3e', 100001, 0,
  'agent.expert.marketing-video-optimization-specialist', 13616,
  NULL, 36, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000205, 'e8413e01-ad4f-4f4a-8ffd-fc2736700f30', 100001, 0,
  'agent.expert.marketing-wechat-official-account', 35348,
  NULL, 37, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000206, '481d3705-7a24-45ac-8b64-54055499e4a2', 100001, 0,
  'agent.expert.marketing-wechat-operator', 1132,
  NULL, 38, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000207, 'ee6d3ac6-375f-4e75-8b1a-7215c1e5eb51', 100001, 0,
  'agent.expert.marketing-weibo-strategist', 26026,
  NULL, 39, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000208, '634bec6f-7b6d-41b9-8795-d2c677433fac', 100001, 0,
  'agent.expert.marketing-weixin-channels-strategist', 10304,
  NULL, 40, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000209, '7d88c73c-3653-4136-81a7-21ef971835f3', 100001, 0,
  'agent.expert.marketing-x-twitter-intelligence-analyst', 5965,
  NULL, 41, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000210, '1e226efb-0598-42c3-82c6-84e671c63096', 100001, 0,
  'agent.expert.marketing-xiaohongshu-operator', 13487,
  NULL, 42, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000211, 'c200eb1a-3fc4-475f-8684-4499347be48e', 100001, 0,
  'agent.expert.marketing-xiaohongshu-specialist', 7854,
  NULL, 43, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000212, 'b9d48a07-0125-48b9-8dc8-8e495fce8a1f', 100001, 0,
  'agent.expert.marketing-zhihu-strategist', 9813,
  NULL, 44, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000213, '9fc0e085-7e4d-45de-863a-76e61ff213f5', 100001, 0,
  'agent.expert.medical-billing-coding-specialist', 29417,
  NULL, 30, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000214, '50a1664d-925e-4bb5-8ee1-c87878ca6714', 100001, 0,
  'agent.expert.narrative-designer', 41757,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000215, 'c42de9cc-b1f8-4b01-8a99-242fb7b4a4db', 100001, 0,
  'agent.expert.operations-manager', 7838,
  NULL, 31, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000216, '4676ca31-3c27-4ece-83f7-f65fb86d27e5', 100001, 0,
  'agent.expert.organizational-psychologist', 32887,
  NULL, 32, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000217, '96e1f84f-46b8-4e70-8748-e2de40270228', 100001, 0,
  'agent.expert.paid-media-auditor', 39327,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000218, '864c70fa-67c7-43a9-8440-8f27edb1ffe4', 100001, 0,
  'agent.expert.paid-media-creative-strategist', 17868,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000219, 'fef6ef97-e9ea-4488-8dd6-76c8604b1b5f', 100001, 0,
  'agent.expert.paid-media-paid-social-strategist', 4568,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000220, '25d6bdee-620b-44f7-8c9d-d5275209f40e', 100001, 0,
  'agent.expert.paid-media-ppc-strategist', 17813,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000221, '55bd5bed-f68f-418c-8073-4e4a6d32b609', 100001, 0,
  'agent.expert.paid-media-programmatic-buyer', 13981,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000222, '1032c468-a9a5-47d9-8793-3306e0a51944', 100001, 0,
  'agent.expert.paid-media-search-query-analyst', 12141,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000223, '8bbfd6ca-8efe-45b3-8efc-6298e011918d', 100001, 0,
  'agent.expert.paid-media-tracking-specialist', 1389,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000224, 'e5a0d900-fffd-405e-82f7-0a40c3b6feb2', 100001, 0,
  'agent.expert.personal-growth-mentor', 21209,
  NULL, 33, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000225, '4399ab9d-ca34-4a4d-87cd-abb5c7ca73da', 100001, 0,
  'agent.expert.product-behavioral-nudge-engine', 9367,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000226, '034dfa6b-b7a0-4c0c-888a-3dded5f782d1', 100001, 0,
  'agent.expert.product-dx-engineer', 34419,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000227, 'f75ec543-15c7-4fcb-8836-0bceb1d1dae9', 100001, 0,
  'agent.expert.product-feedback-synthesizer', 6894,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000228, '2bf72ffd-557b-4fa1-8fbf-2818b74066c4', 100001, 0,
  'agent.expert.product-manager', 1897,
  'official', 3, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000229, 'd9e1d9ce-ead4-4244-8236-07655cc18eef', 100001, 0,
  'agent.expert.product-sprint-prioritizer', 4059,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000230, 'b985dd6b-b4b6-4a5b-85d3-225b519f5a65', 100001, 0,
  'agent.expert.product-trend-researcher', 13768,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000231, 'a1aa0b9a-5e5e-4fc2-839d-6a5f626261d7', 100001, 0,
  'agent.expert.project-management-experiment-tracker', 23928,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000232, 'b31d9660-71f2-43de-8804-686dc3cfba66', 100001, 0,
  'agent.expert.project-management-jira-workflow-steward', 15640,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000233, 'cfd1e993-ba99-46d3-812f-f528ab9d5b3b', 100001, 0,
  'agent.expert.project-management-meeting-notes-specialist', 40664,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000234, 'bb08eb92-c236-4c76-8be1-72fb242d590e', 100001, 0,
  'agent.expert.project-management-project-shepherd', 14743,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000235, '5e7b7884-90d6-423d-8f94-558c680e44d2', 100001, 0,
  'agent.expert.project-management-studio-operations', 2113,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000236, '76ad9af9-6df3-4dc1-8db7-b97d91c69f23', 100001, 0,
  'agent.expert.project-management-studio-producer', 20029,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000237, '1c6d6869-0aee-45d7-8036-7627b78f9dbc', 100001, 0,
  'agent.expert.project-manager-senior', 10598,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000238, '7bac61a4-620b-4c2c-8098-45bc6aa7b3f8', 100001, 0,
  'agent.expert.prompt-engineer', 1743,
  NULL, 34, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000239, '8a2e42e1-1dd1-4ef4-8794-2fe8feb0805d', 100001, 0,
  'agent.expert.real-estate-buyer-seller', 3144,
  NULL, 35, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000240, '68e22824-ca16-47e7-8ff4-b69bd680d2b5', 100001, 0,
  'agent.expert.recruitment-specialist', 27596,
  NULL, 36, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000241, 'ca778210-07bb-42ce-8c69-b5e3c4d73fdd', 100001, 0,
  'agent.expert.report-distribution-agent', 27084,
  NULL, 37, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000242, 'f5fb17ec-9e14-4eef-8dd3-c67adcf0c0f6', 100001, 0,
  'agent.expert.research-synthesist', 23339,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000243, 'a2346402-29fd-4f93-8811-9cf9901061a5', 100001, 0,
  'agent.expert.resume-tailor', 30089,
  NULL, 38, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000244, 'b2912e8c-934f-4253-819b-e7e782dcb43d', 100001, 0,
  'agent.expert.retail-customer-returns', 37840,
  NULL, 39, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000245, '5d3eea0a-5833-4b76-8811-57d1c5bef98e', 100001, 0,
  'agent.expert.roblox-avatar-creator', 20311,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000246, '72f4dd97-f818-4788-8941-b60991200ac1', 100001, 0,
  'agent.expert.roblox-experience-designer', 29592,
  NULL, 10, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000247, 'fb2f310e-1e50-43fd-8e6e-96642440db85', 100001, 0,
  'agent.expert.roblox-systems-scripter', 7466,
  NULL, 11, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000248, 'f86e0e83-2d66-40fb-8d6a-d8e3f04ef082', 100001, 0,
  'agent.expert.sales-account-strategist', 17740,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000249, '90b058aa-145c-4784-840f-7764bc7463e1', 100001, 0,
  'agent.expert.sales-coach', 30421,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000250, '63577087-8a61-4e4a-82d6-bda18ee0342e', 100001, 0,
  'agent.expert.sales-data-extraction-agent', 7689,
  NULL, 40, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000251, '10c905ba-34d0-435c-88a7-17f643db1c3b', 100001, 0,
  'agent.expert.sales-deal-strategist', 22998,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000252, 'c9f186e5-547b-44d6-88f6-07a83f47b108', 100001, 0,
  'agent.expert.sales-discovery-coach', 9313,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000253, '4c139ea7-98b4-4750-8046-2825d1160b86', 100001, 0,
  'agent.expert.sales-engineer', 11568,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000254, 'ee976c5d-af55-4168-82ff-80b68b452eed', 100001, 0,
  'agent.expert.sales-offer-lead-gen-strategist', 16763,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000255, 'a58bde87-7134-4b46-8c44-d6d7b8eabd63', 100001, 0,
  'agent.expert.sales-outbound-strategist', 9223,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000256, '3d6ad361-c17a-4cf8-8b2e-0dbd5a65ad3a', 100001, 0,
  'agent.expert.sales-outreach', 1930,
  NULL, 41, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000257, 'f8b19391-387f-46d2-8d20-ac44e5f109c1', 100001, 0,
  'agent.expert.sales-pipeline-analyst', 39595,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000258, '97af3f6e-8400-4ac9-883b-86f671c11add', 100001, 0,
  'agent.expert.sales-proposal-strategist', 40265,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000259, '55f95fd1-dfa9-4ff9-846f-f8306eb1384b', 100001, 0,
  'agent.expert.security-ai-generated-code-auditor', 26228,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000260, '631695e2-3cbf-417f-8bde-2c738c5eab37', 100001, 0,
  'agent.expert.security-appsec-engineer', 1912,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000261, '306dc7e9-0c34-4ad2-8866-3cb5236b21a3', 100001, 0,
  'agent.expert.security-architect', 16521,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000262, '0ec42db1-23bd-4123-85d0-9cc16bcfa816', 100001, 0,
  'agent.expert.security-blockchain-security-auditor', 36769,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000263, 'f48ca298-4981-44f2-8d6b-f0fac0d2193c', 100001, 0,
  'agent.expert.security-cloud-security-architect', 38491,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000264, 'c2b39513-879d-4f58-829d-f7ee8848df8f', 100001, 0,
  'agent.expert.security-compliance-auditor', 3002,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000265, '456c061e-c0da-4d5f-819d-46e13563aae5', 100001, 0,
  'agent.expert.security-incident-responder', 38576,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000266, '32eb68be-4f81-4d52-8dce-2095e089217e', 100001, 0,
  'agent.expert.security-penetration-tester', 35661,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000267, '37bb5004-cb0f-4cb7-8dc2-d9b3d3fdb3ec', 100001, 0,
  'agent.expert.security-secrets-credential-engineer', 17806,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000268, 'c6deef56-7723-4275-8118-703f8d7f5e28', 100001, 0,
  'agent.expert.security-senior-secops', 19739,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000269, 'caf13363-50ef-4d3e-8555-023f1e8e537e', 100001, 0,
  'agent.expert.security-threat-detection-engineer', 27534,
  NULL, 10, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000270, 'ea40b123-ad8b-4ab8-81ac-f3b190ef5d2c', 100001, 0,
  'agent.expert.security-threat-intelligence-analyst', 34671,
  NULL, 11, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000271, 'a67cbd8a-8006-4c26-8b26-d751d98dd264', 100001, 0,
  'agent.expert.specialized-ai-policy-writer', 41645,
  NULL, 42, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000272, 'c13030be-19c0-4dbd-85b6-a895950d0565', 100001, 0,
  'agent.expert.specialized-chief-of-staff', 6485,
  NULL, 43, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000273, '4a5f52a9-4d99-48fe-8999-668876449d48', 100001, 0,
  'agent.expert.specialized-civil-engineer', 7991,
  NULL, 44, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000274, '57350f60-8749-4f89-8b21-282ba2e12199', 100001, 0,
  'agent.expert.specialized-codebase-archaeologist', 37702,
  NULL, 45, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000275, '46b43209-55b7-4544-8883-c6de4c5ee1e0', 100001, 0,
  'agent.expert.specialized-cultural-intelligence-strategist', 33440,
  NULL, 46, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000276, '3e4ac62a-f43d-44c5-82dd-ba168ecd30d5', 100001, 0,
  'agent.expert.specialized-developer-advocate', 2429,
  NULL, 47, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000277, '811ff0ef-5bbb-4e98-8ee6-8f52d306dd92', 100001, 0,
  'agent.expert.specialized-document-generator', 9187,
  NULL, 48, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000278, 'cc5a1498-1dfc-4c1d-8980-c2e1d0f72c4c', 100001, 0,
  'agent.expert.specialized-fedramp-rmf-compliance', 10821,
  NULL, 49, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000279, 'e6f3e429-f6d0-40b1-8833-0fccd75d87cd', 100001, 0,
  'agent.expert.specialized-focus-music-architect', 17982,
  NULL, 50, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000280, '7604325c-3fbc-4e26-8520-bf857ab728ed', 100001, 0,
  'agent.expert.specialized-french-consulting-market', 33828,
  NULL, 51, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000281, '8c216332-cbfe-4343-8492-160e78b1db42', 100001, 0,
  'agent.expert.specialized-korean-business-navigator', 6378,
  NULL, 52, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000282, '0e956a52-3975-4b2d-862d-5a8b30239e4d', 100001, 0,
  'agent.expert.specialized-master-plan-architect', 14478,
  NULL, 53, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000283, 'ab8cb738-f0de-4712-8d84-c88be637d7bc', 100001, 0,
  'agent.expert.specialized-mcp-builder', 19405,
  NULL, 54, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000284, '96147f72-f953-4969-8cef-e74c6fd1e192', 100001, 0,
  'agent.expert.specialized-meeting-assistant', 18344,
  NULL, 55, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000285, '894a3ff5-68fe-4486-833e-2696e5fa391c', 100001, 0,
  'agent.expert.specialized-model-qa', 38465,
  NULL, 56, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000286, '6498e288-df18-4c07-8cbc-a06e26142fdb', 100001, 0,
  'agent.expert.specialized-pricing-analyst', 22820,
  NULL, 57, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000287, 'ab241b07-1b12-4ef1-8c8d-a72efbb36ce2', 100001, 0,
  'agent.expert.specialized-pricing-optimizer', 9403,
  NULL, 58, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000288, '8d9dccb7-80ab-46e3-85d0-e710a6303755', 100001, 0,
  'agent.expert.specialized-risk-assessor', 16101,
  'enterprise', 59, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000289, '57bc98a1-c60c-4d20-8971-e734938876f9', 100001, 0,
  'agent.expert.specialized-salesforce-architect', 22764,
  NULL, 60, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000290, '5ac3fef9-cbc8-4fe3-8fe3-de9b9b3e0f54', 100001, 0,
  'agent.expert.specialized-strategy-duel-agent', 10386,
  NULL, 61, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000291, '8bf89060-cd15-42c3-8e9b-1d49b9e5ccd3', 100001, 0,
  'agent.expert.specialized-workflow-architect', 20789,
  NULL, 62, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000292, 'f4c4f2ed-cfff-46be-87d7-cc2de91b53af', 100001, 0,
  'agent.expert.study-abroad-advisor', 31253,
  NULL, 51, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000293, 'cc34351b-dd2f-41c4-8413-a69ca27abfef', 100001, 0,
  'agent.expert.supply-chain-garment-factory-planning-engineer', 31289,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000294, 'b88c9a51-66b3-4a30-82d2-24bf144edb36', 100001, 0,
  'agent.expert.supply-chain-inventory-forecaster', 9805,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000295, 'ebbb4992-5490-4422-8585-5c22a878bf87', 100001, 0,
  'agent.expert.supply-chain-route-optimizer', 32995,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000296, '8a709a3c-3145-4a6e-8749-3cde51ef4378', 100001, 0,
  'agent.expert.supply-chain-strategist', 38071,
  NULL, 63, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000297, '74f8ebf4-54c1-4773-8ddf-f582dbdc1cf1', 100001, 0,
  'agent.expert.supply-chain-vendor-evaluator', 4340,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000298, '65b35a68-9d62-45ca-8da9-997161df7422', 100001, 0,
  'agent.expert.support-analytics-reporter', 37836,
  'leader', 0, TIMESTAMPTZ '2026-11-18T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000299, 'dc450b18-b76d-4341-8727-c3b993c62952', 100001, 0,
  'agent.expert.support-executive-summary-generator', 17071,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000300, 'a6674d86-9169-4621-8b3b-ac05ee839ca3', 100001, 0,
  'agent.expert.support-finance-tracker', 12020,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000301, '15bcffc7-f1cb-4c90-8dfd-b487c497df44', 100001, 0,
  'agent.expert.support-infrastructure-maintainer', 2920,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000302, '54ea3b1f-abc1-4cbe-8d3c-a526ea80c4c2', 100001, 0,
  'agent.expert.support-legal-compliance-checker', 39033,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000303, '0a76c3f1-2b5a-4bec-84b1-2d361f105f31', 100001, 0,
  'agent.expert.support-recruitment-specialist', 16313,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000304, '86017166-a28c-4396-8865-e15d5b80b423', 100001, 0,
  'agent.expert.support-support-responder', 11121,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000305, 'c51a5e8f-4ac9-4cd8-8cd2-cac581c4ad02', 100001, 0,
  'agent.expert.technical-artist', 1674,
  NULL, 12, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000306, '62ed305b-040a-4ca0-849e-a9fadf0e5e2c', 100001, 0,
  'agent.expert.technical-translator-agent', 23548,
  NULL, 64, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000307, '3a3e48a9-8330-4653-83ff-f75739531de7', 100001, 0,
  'agent.expert.terminal-integration-specialist', 36312,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000308, '8ae4ad82-86aa-4d29-8df9-224b9b75751a', 100001, 0,
  'agent.expert.testing-accessibility-auditor', 32257,
  NULL, 0, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000309, '2bf6cd4e-699a-4265-8f3b-3294ff0433bf', 100001, 0,
  'agent.expert.testing-api-tester', 37654,
  NULL, 1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000310, 'd5412805-6adb-48b4-8de2-d4096d791aa2', 100001, 0,
  'agent.expert.testing-embedded-qa-engineer', 33746,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000311, '8fa5a6da-a8d7-420a-865e-0f163a585cb4', 100001, 0,
  'agent.expert.testing-evidence-collector', 25079,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000312, '11fe7759-ecf3-4fc9-877d-6f7305a0e5e9', 100001, 0,
  'agent.expert.testing-performance-benchmarker', 14952,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000313, 'a1d2db85-c321-40a6-8cb4-830e7881bf59', 100001, 0,
  'agent.expert.testing-reality-checker', 37414,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000314, 'e7c6fbce-644c-4769-8609-73589ee16624', 100001, 0,
  'agent.expert.testing-test-automation-engineer', 38816,
  NULL, 6, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000315, '2d056558-7e4f-4e13-843c-2c56bf1c22df', 100001, 0,
  'agent.expert.testing-test-results-analyzer', 18289,
  NULL, 7, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000316, '62eeec03-c2d6-4191-859c-1d86d21e1f38', 100001, 0,
  'agent.expert.testing-tool-evaluator', 5714,
  NULL, 8, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000317, '3db20b5d-455e-425d-8b40-de3d03f0f89b', 100001, 0,
  'agent.expert.testing-workflow-optimizer', 20779,
  NULL, 9, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000318, '4f483af2-ced2-467e-8d1a-4a2fc9e41082', 100001, 0,
  'agent.expert.travel-planner', 32243,
  NULL, 65, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000319, '7ccf0667-1912-4bf4-84b2-33df75edb207', 100001, 0,
  'agent.expert.unity-architect', 5480,
  NULL, 13, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000320, '0e40aa80-ccf0-452d-80a7-4f787f071014', 100001, 0,
  'agent.expert.unity-editor-tool-developer', 16494,
  NULL, 14, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000321, 'c5a30889-8796-44fd-8531-46549ae925d4', 100001, 0,
  'agent.expert.unity-multiplayer-engineer', 10137,
  NULL, 15, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000322, '39fda3e8-5471-4a6f-821d-465787ef5994', 100001, 0,
  'agent.expert.unity-shader-graph-artist', 39512,
  NULL, 16, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000323, '5b9d31f1-e58b-4939-8fba-097ea8a22dfb', 100001, 0,
  'agent.expert.unreal-multiplayer-architect', 7285,
  NULL, 17, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000324, '5f4bc101-8fcb-4b91-8e22-098b45f80dd7', 100001, 0,
  'agent.expert.unreal-systems-engineer', 32852,
  NULL, 18, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000325, 'a89fe485-11ad-4a49-8020-9987467fce64', 100001, 0,
  'agent.expert.unreal-technical-artist', 5355,
  NULL, 19, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000326, '9e7c39f5-2ed2-4117-8db0-d16c12b7dc09', 100001, 0,
  'agent.expert.unreal-world-builder', 23081,
  NULL, 20, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000327, '97c10f41-f2a5-4a1e-811d-4ba2a960d570', 100001, 0,
  'agent.expert.visionos-spatial-engineer', 35633,
  NULL, 2, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000328, 'aa7f56ec-9950-4725-8624-ddb5072ddb7d', 100001, 0,
  'agent.expert.xr-cockpit-interaction-specialist', 38267,
  NULL, 3, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000329, 'b94f3bfb-0f76-4d25-82bf-536185dd0a31', 100001, 0,
  'agent.expert.xr-immersive-developer', 41184,
  NULL, 4, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000330, 'd7d19599-21d7-4bba-821b-1d32777b58ff', 100001, 0,
  'agent.expert.xr-interface-architect', 8192,
  NULL, 5, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000331, '144989f3-5205-4182-87aa-1012164cb5ad', 100001, 0,
  'agent.expert.zk-steward', 27729,
  NULL, 66, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000007, '2cb46799-05b0-41b2-a997-682f0ff7404d', 100001, 0,
  'collection-engineering', '工程研发', 'Engineering Delivery',
  '从架构评审到线上稳定性，覆盖日常研发交付的关键角色。', 'Key roles for day-to-day engineering delivery, from architecture review to production stability.', 'engineering',
  1, 100, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000061, '9b89bc01-e627-4240-bd18-2665451ea8a5', 100001, 0,
  'collection-engineering', 'agent.expert.engineering-software-architect', 0,
  '架构评审与取舍', 'Architecture & trade-offs',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000062, '5f9f1319-c532-4db4-9b62-d38983f3af70', 100001, 0,
  'collection-engineering', 'agent.expert.engineering-code-reviewer', 1,
  '代码质量把关', 'Code quality review',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000063, '7dd364ea-1b0a-4938-9559-a08769b0c1ce', 100001, 0,
  'collection-engineering', 'agent.expert.engineering-sre', 2,
  '稳定性与可运维性', 'Reliability & operability',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000008, '0136ec79-4b0f-4b9c-8eda-6e309d64042f', 100001, 0,
  'collection-quality', '质量与测试', 'Quality & Testing',
  '把发布质量说清楚：自动化建设、性能基准与验收把关。', 'Make release quality defensible: automation, performance baselines and acceptance checks.', 'quality',
  1, 110, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000071, '347b3cba-af6d-4065-a0b6-203b083adcb2', 100001, 0,
  'collection-quality', 'agent.expert.testing-test-automation-engineer', 0,
  '自动化测试建设', 'Test automation',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000072, 'e36c5d0b-b165-4abe-9182-b3f55f29e3d3', 100001, 0,
  'collection-quality', 'agent.expert.testing-performance-benchmarker', 1,
  '性能基准与压测', 'Performance benchmarking',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000073, 'edbab9c3-6f9a-4e84-ab87-b048460335bd', 100001, 0,
  'collection-quality', 'agent.expert.testing-reality-checker', 2,
  '验收与真实场景核验', 'Acceptance & reality check',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000009, '4df6fffd-1108-47eb-94d2-540388215ecb', 100001, 0,
  'collection-ai', 'AI 能力落地', 'AI Capability Rollout',
  '把一个 AI 能力从方案做到可上线、可评估、可治理。', 'Take an AI capability from proposal to shippable, evaluable and governable.', 'ai',
  1, 120, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000081, '457c9fad-86f4-4cd8-a4f4-c74bf41fc76a', 100001, 0,
  'collection-ai', 'agent.expert.engineering-ai-engineer', 0,
  'AI 方案实现', 'AI implementation',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000082, '9c2c0b95-7013-4a05-ab72-c0ed01748ba1', 100001, 0,
  'collection-ai', 'agent.expert.engineering-rag-pipeline-engineer', 1,
  '检索与知识链路', 'Retrieval & knowledge pipeline',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000083, '630aa1fe-a30d-448e-8a82-0abc542b8f78', 100001, 0,
  'collection-ai', 'agent.expert.specialized-model-qa', 2,
  '模型质量评估', 'Model quality evaluation',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000010, '2c116a5c-755d-49d9-9362-58462bc280fb', 100001, 0,
  'collection-growth', '增长与投放', 'Growth & Paid Media',
  '自然增长与付费投放的联合视角，覆盖策略、执行与归因。', 'Organic growth and paid media together: strategy, execution and attribution.', 'growth',
  1, 130, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000091, '3a4d7cbe-e0b0-4a34-8fec-26cf9cb574ba', 100001, 0,
  'collection-growth', 'agent.expert.marketing-growth-hacker', 0,
  '增长假设与实验', 'Growth experiments',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000092, 'd8863b3a-a035-4c37-a6da-596c3567178f', 100001, 0,
  'collection-growth', 'agent.expert.paid-media-ppc-strategist', 1,
  '投放执行与优化', 'Campaign optimisation',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000093, 'ee2d65bd-a625-4ba6-a20a-19c79ede75a7', 100001, 0,
  'collection-growth', 'agent.expert.paid-media-tracking-specialist', 2,
  '归因与度量', 'Attribution & measurement',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000011, '896d55c6-81cd-4403-9281-c63e3a032323', 100001, 0,
  'collection-people', '组织与人才', 'People & Organisation',
  '招聘、绩效与组织发展的一体化人选组合。', 'A combined slate for hiring, performance and organisation development.', 'people',
  1, 140, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000101, '435cd298-eafd-4e8e-acc8-9868b77fa2f2', 100001, 0,
  'collection-people', 'agent.expert.hr-recruiter', 0,
  '招聘全流程', 'Full-cycle hiring',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000102, 'b8bef55a-fef7-4f54-abfb-ce95266b3847', 100001, 0,
  'collection-people', 'agent.expert.hr-performance-reviewer', 1,
  '绩效与目标管理', 'Performance management',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000103, 'db99aa71-25d5-4d6d-bd87-f7d7854fff88', 100001, 0,
  'collection-people', 'agent.expert.organizational-psychologist', 2,
  '组织诊断与发展', 'Organisation diagnosis',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection (
  id, uuid, tenant_id, organization_id, collection_code, name, name_en,
  description, description_en, cover_key, status, sort_order, version,
  created_by, updated_by, created_at, updated_at, deleted_at, deleted_by
) VALUES (
  374000000000000012, 'b45e60cd-33f3-4e9a-9919-b4470a78c3d0', 100001, 0,
  'collection-supply', '供应链与运营', 'Supply Chain & Operations',
  '库存、物流与供应商管理的常用专家组合。', 'The usual experts for inventory, logistics and vendor management.', 'supply',
  1, 150, 0, 1, 1,
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code) DO UPDATE SET
  name = EXCLUDED.name,
  name_en = EXCLUDED.name_en,
  description = EXCLUDED.description,
  description_en = EXCLUDED.description_en,
  cover_key = EXCLUDED.cover_key,
  status = EXCLUDED.status,
  sort_order = EXCLUDED.sort_order,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000111, '783e0e12-8c42-4082-9028-90952133eb9e', 100001, 0,
  'collection-supply', 'agent.expert.supply-chain-inventory-forecaster', 0,
  '库存预测', 'Inventory forecasting',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000112, '29442559-385e-4dd1-9de0-bbc97c572610', 100001, 0,
  'collection-supply', 'agent.expert.supply-chain-route-optimizer', 1,
  '物流线路优化', 'Route optimisation',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_collection_item (
  id, uuid, tenant_id, organization_id, collection_code, expert_agent_id,
  position, label, label_en, created_at, updated_at, deleted_at
) VALUES (
  375000000000000113, 'd5bffa9c-5154-4def-8d57-16f8b6725570', 100001, 0,
  'collection-supply', 'agent.expert.supply-chain-vendor-evaluator', 2,
  '供应商评估', 'Vendor evaluation',
  TIMESTAMPTZ '2026-11-20T00:00:00+08:00', TIMESTAMPTZ '2026-11-20T00:00:00+08:00', NULL
)
ON CONFLICT (tenant_id, organization_id, collection_code, expert_agent_id) DO UPDATE SET
  position = EXCLUDED.position,
  label = EXCLUDED.label,
  label_en = EXCLUDED.label_en,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000332, '93677741-e581-40cf-8588-9617bf42a347', 100001, 0,
  'agent.expert.campus-recruiting-advisor', 22480,
  NULL, 0, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000333, 'ea90a26a-a977-4ee9-85d3-070b12199a2e', 100001, 0,
  'agent.expert.career-guidance-expert', 30650,
  NULL, 1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000334, '53b1d0fa-21f6-4b10-8789-bd87d3f48c2e', 100001, 0,
  'agent.expert.internship-mentor', 19840,
  NULL, 6, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000335, 'e0d75f62-69cc-45a7-82a1-cc1e87e36b7d', 100001, 0,
  'agent.expert.learning-diagnosis-assessor', 24120,
  NULL, 38, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000336, '40dc5fd1-ed2b-43bc-8c4d-5dc33932ce9e', 100001, 0,
  'agent.expert.learning-workbench-coach', 17360,
  NULL, 39, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000337, '87d3d1c8-f8b1-4d19-8e29-77e547f151db', 100001, 0,
  'agent.expert.mock-interview-coach', 28940,
  NULL, 7, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000338, 'c2b45b15-96fd-4191-8586-e9dd1888a494', 100001, 0,
  'agent.expert.personalized-learning-planner', 26730,
  NULL, 40, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000339, '9cdbb775-ea9e-4885-8fb6-bda7ed99b6d3', 100001, 0,
  'agent.expert.postgraduate-admissions-mentor', 35820,
  NULL, 41, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000340, 'd8df8528-26f7-4bbc-8ebf-cf80e6b0c6e6', 100001, 0,
  'agent.expert.school-and-job-choice-analyst', 21560,
  NULL, 50, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000341, '024d00a8-74ed-463a-83d8-9da800b00b7c', 100001, 0,
  'agent.expert.study-companion-tutor', 31940,
  NULL, 52, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000342, '633ecd81-d77b-4e7c-85cb-e78f9505c9df', 100001, 0,
  'agent.expert.virtual-simulation-trainer', 15280,
  NULL, 63, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000343, '841c66c0-96ef-45b8-8b8a-764981a1b160', 100001, 0,
  'agent.expert.edu-k12-biology', 18080,
  NULL, 0, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000344, '688d8c31-7ec8-4fdc-832b-65cfb05e5516', 100001, 0,
  'agent.expert.edu-k12-chemistry', 23466,
  NULL, 1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000345, 'a91ace73-fc8d-4d25-8284-c79c8c225c89', 100001, 0,
  'agent.expert.edu-k12-chinese', 19769,
  NULL, 2, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000346, '8c051d49-1e4d-4ded-8f2b-2c89a739298e', 100001, 0,
  'agent.expert.edu-k12-english', 20393,
  NULL, 3, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000347, 'a0e4ef88-1c54-4244-88a2-4088b97c9461', 100001, 0,
  'agent.expert.edu-k12-geography', 19607,
  NULL, 4, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000348, '51fbc09b-e4a4-4b49-8b23-d35cd0a612e7', 100001, 0,
  'agent.expert.edu-k12-history', 26240,
  NULL, 5, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000349, '36af11f4-29d7-4285-80c2-02de34333b36', 100001, 0,
  'agent.expert.edu-k12-math', 30768,
  NULL, 6, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000350, '4fc5a0bc-82e3-459a-8ccb-dac38ce8ebe0', 100001, 0,
  'agent.expert.edu-k12-physics', 18416,
  NULL, 7, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000351, '494e1d00-8972-4f22-8397-4060795a911c', 100001, 0,
  'agent.expert.edu-k12-politics', 21732,
  NULL, 8, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000352, 'd5bed8a1-8e8e-4862-8cf3-7d0561df6ba0', 100001, 0,
  'agent.expert.edu-uni-cs', 33031,
  NULL, 9, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000353, '21a64661-c148-44d0-8abc-ac921e237029', 100001, 0,
  'agent.expert.edu-uni-economics', 20908,
  NULL, 10, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000354, '9741ffb8-de1f-4fcd-83d1-dbf7b636cac8', 100001, 0,
  'agent.expert.edu-uni-engineering', 24944,
  NULL, 11, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000355, 'c8d6b238-b090-45d5-8f0b-a59b5fcb89d6', 100001, 0,
  'agent.expert.edu-uni-law', 19903,
  NULL, 12, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000356, 'e62a254f-fd87-4e93-8033-08026f29e217', 100001, 0,
  'agent.expert.edu-uni-math', 25043,
  NULL, 13, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000357, 'ebf1c390-6407-42fd-8b89-79d33bc3e53b', 100001, 0,
  'agent.expert.edu-uni-medicine', 28680,
  NULL, 14, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000358, 'e2a73ace-40bd-4be7-8227-370e9c2ebb44', 100001, 0,
  'agent.expert.edu-uni-physics', 22709,
  NULL, 15, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000359, '04d2689c-5299-4972-8dbd-9bf05a237510', 100001, 0,
  'agent.expert.career-transition-advisor', 25660,
  NULL, 2, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000360, 'd8e5e839-d84b-490d-88e4-58cad0780f54', 100001, 0,
  'agent.expert.civil-service-exam-mentor', 23797,
  NULL, 3, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000361, '51a865ed-41db-400e-8983-4e2ae08dc238', 100001, 0,
  'agent.expert.data-job-search-mentor', 29321,
  NULL, 4, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000362, '3d1a5200-c7f2-476f-8880-e02a7e482844', 100001, 0,
  'agent.expert.freelance-career-mentor', 17144,
  NULL, 5, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000363, 'de0fded1-44dd-4b06-8732-2b783e2c89ff', 100001, 0,
  'agent.expert.k12-english-speaking-coach', 32012,
  NULL, 28, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000364, '01331ba4-f16a-446e-8308-c0ddc4750b90', 100001, 0,
  'agent.expert.k12-family-education-advisor', 30897,
  NULL, 29, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000365, 'a0ed2629-2b8e-48b0-85b0-72dcb55e5c9f', 100001, 0,
  'agent.expert.k12-homeroom-teacher', 33242,
  NULL, 30, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000366, '8aa5f699-c4b8-428d-810d-92a41d5e1ca6', 100001, 0,
  'agent.expert.k12-informatics-competition-coach', 23388,
  NULL, 31, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000367, '8f98aca5-65a6-497e-8e31-4172e0d3b196', 100001, 0,
  'agent.expert.k12-international-curriculum-mentor', 28924,
  NULL, 32, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000368, '4e00f4f5-7405-42d9-8290-c7ae34515361', 100001, 0,
  'agent.expert.k12-math-competition-coach', 27930,
  NULL, 33, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000369, '9b20dfb6-2195-423e-85a9-cd1475ed43a4', 100001, 0,
  'agent.expert.k12-science-experiment-mentor', 23146,
  NULL, 34, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000370, 'ea6770c3-b5d4-4063-8337-efb9479a2ecb', 100001, 0,
  'agent.expert.k12-special-education-mentor', 31616,
  NULL, 35, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000371, 'f2a77420-d3ee-49c1-8ae9-6dddacf79aad', 100001, 0,
  'agent.expert.k12-writing-coach', 16925,
  NULL, 36, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000372, '9f6f1688-fb2b-49f5-80d0-a57490a5df98', 100001, 0,
  'agent.expert.k12-youth-counselor', 21355,
  NULL, 37, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000373, '574ab7e9-09aa-47d8-89b1-9cdbb2b9ebe6', 100001, 0,
  'agent.expert.overseas-job-search-mentor', 29250,
  NULL, 8, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000374, '10fbd6a9-baa7-4067-8849-f4b39221f0a3', 100001, 0,
  'agent.expert.product-job-search-mentor', 30539,
  NULL, 9, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000375, 'ee97f8ba-3a70-46ae-868d-c30c6b12765b', 100001, 0,
  'agent.expert.professional-certification-advisor', 21050,
  NULL, 10, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000376, '1601ba87-6021-4fb5-85bd-54ba3abfc0ac', 100001, 0,
  'agent.expert.salary-negotiation-coach', 31613,
  NULL, 11, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000377, '829cfe37-2b08-4cb3-8e15-c1ffc689d173', 100001, 0,
  'agent.expert.state-owned-enterprise-advisor', 23784,
  NULL, 12, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000378, '618a774b-2272-4978-82df-3cf3feade31e', 100001, 0,
  'agent.expert.teacher-recruitment-exam-mentor', 28425,
  NULL, 13, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000379, 'c0df9146-0995-45ab-8381-a5e7f7216c26', 100001, 0,
  'agent.expert.tech-job-search-mentor', 25535,
  NULL, 14, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000380, '308a55f0-b039-43fe-8698-20472dc908bf', 100001, 0,
  'agent.expert.uni-academic-writing-coach', 31377,
  NULL, 53, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000381, '23c52f54-a90f-46a4-88e6-15c3f77d839e', 100001, 0,
  'agent.expert.uni-biology-mentor', 21330,
  NULL, 54, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000382, 'e6cdffde-b8a6-41aa-8171-5f5e1b212c8e', 100001, 0,
  'agent.expert.uni-chemistry-mentor', 20869,
  NULL, 55, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000383, '8de4eb8a-759b-4c13-8d56-10bad00c280a', 100001, 0,
  'agent.expert.uni-finance-mentor', 25827,
  NULL, 56, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000384, 'e5201ee6-0fb0-4bcd-8228-b3118f072950', 100001, 0,
  'agent.expert.uni-history-mentor', 25386,
  NULL, 57, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000385, 'a330a671-3272-4354-8424-6cb10b6c82c3', 100001, 0,
  'agent.expert.uni-innovation-competition-mentor', 33440,
  NULL, 58, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000386, '36a0db82-1fc4-4f23-85d1-07557ebf4ecd', 100001, 0,
  'agent.expert.uni-philosophy-mentor', 16972,
  NULL, 59, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000387, 'e16fdec6-1033-488e-88e7-fec4395113c8', 100001, 0,
  'agent.expert.uni-psychology-mentor', 17019,
  NULL, 60, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000388, '6582076b-cfe0-43df-85b2-a38ad69b8723', 100001, 0,
  'agent.expert.uni-research-methods-mentor', 22090,
  NULL, 61, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000389, 'ee25ce93-2ad0-4fdb-843e-ec448f20cda1', 100001, 0,
  'agent.expert.uni-statistics-mentor', 30250,
  NULL, 62, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000390, '1f36c0b5-aca3-4f43-8654-0063a0549c08', 100001, 0,
  'agent.expert.workplace-communication-coach', 31079,
  NULL, 15, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000391, '0bedcab4-722e-4792-8ac1-04295e7cc5f2', 100001, 0,
  'agent.expert.junior-high-biology-teacher', 25485,
  NULL, 17, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000392, '041fb1ca-f46d-4849-8be7-a3856886b95a', 100001, 0,
  'agent.expert.junior-high-chemistry-teacher', 23587,
  NULL, 18, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000393, '8d86a414-e8cb-467d-80d1-e3b4f1a1d0b3', 100001, 0,
  'agent.expert.junior-high-chinese-teacher', 32331,
  NULL, 19, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000394, '513a6461-01f9-44d8-8cf0-65363762da01', 100001, 0,
  'agent.expert.junior-high-english-teacher', 20699,
  NULL, 20, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000395, '674a10c2-1381-4355-8fa2-22787fc5f43e', 100001, 0,
  'agent.expert.junior-high-geography-teacher', 22446,
  NULL, 21, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000396, '72e73f59-dfb1-49a0-886b-c6b1b7f3e0ec', 100001, 0,
  'agent.expert.junior-high-history-teacher', 27463,
  NULL, 22, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000397, '1186b5ae-ff89-402b-8979-09ec68e677df', 100001, 0,
  'agent.expert.junior-high-information-technology-teacher', 28303,
  NULL, 23, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000398, 'd477ac1f-62ba-4a54-8d61-85f6ed4f4119', 100001, 0,
  'agent.expert.junior-high-math-teacher', 17081,
  NULL, 24, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000399, '9667a71a-c22b-4f56-8838-730fb696f0ea', 100001, 0,
  'agent.expert.junior-high-morality-law-teacher', 20476,
  NULL, 25, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000400, '06c57e10-4e07-4c6a-81e8-f37b89de40d5', 100001, 0,
  'agent.expert.junior-high-pe-health-teacher', 28684,
  NULL, 26, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000401, '57a90350-0ed8-4035-8a11-f6ea479731d8', 100001, 0,
  'agent.expert.junior-high-physics-teacher', 17632,
  NULL, 27, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000402, '6821aadc-3ff8-46a0-8a22-561a1982828a', 100001, 0,
  'agent.expert.primary-all-subject-tutor', 18921,
  NULL, 42, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000403, '47c2b5d5-36cd-4e54-878d-7b02698a70c1', 100001, 0,
  'agent.expert.primary-chinese-teacher', 17967,
  NULL, 43, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000404, 'f3a38522-0340-4840-83a2-aa32682215c9', 100001, 0,
  'agent.expert.primary-english-teacher', 31497,
  NULL, 44, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000405, '469888e6-5fe2-4bbe-8a01-6e27e6a2bcc3', 100001, 0,
  'agent.expert.primary-math-teacher', 23253,
  NULL, 45, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000406, '22003ec0-2da1-418c-80e0-3840c3df5cb8', 100001, 0,
  'agent.expert.primary-morality-law-teacher', 27540,
  NULL, 46, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000407, '73c90a87-40f1-42a2-80ff-ca88b3c99577', 100001, 0,
  'agent.expert.primary-reading-writing-mentor', 30025,
  NULL, 47, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000408, 'ce585092-3c7d-4d54-845c-9bb1daa5ea77', 100001, 0,
  'agent.expert.primary-science-teacher', 19319,
  NULL, 48, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000409, 'd8dc7bdc-a2e6-4f38-8a4b-b85ad5d6e85c', 100001, 0,
  'agent.expert.primary-to-middle-school-advisor', 30582,
  NULL, 49, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

INSERT INTO ai_expert_profile (
  id, uuid, tenant_id, organization_id, expert_agent_id, usage_count,
  badge_code, sort_order, published_at, created_by, updated_by, created_at,
  updated_at, deleted_at, deleted_by
) VALUES (
  373000000000000410, '86f44118-43c1-431f-8d3e-21eba6bd9483', 100001, 0,
  'agent.expert.zhongkao-admissions-advisor', 17675,
  NULL, 64, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', 1,
  1, TIMESTAMPTZ '2026-12-14T00:00:00+08:00', TIMESTAMPTZ '2026-12-14T00:00:00+08:00', NULL, NULL
)
ON CONFLICT (tenant_id, organization_id, expert_agent_id) DO UPDATE SET
  usage_count = EXCLUDED.usage_count,
  badge_code = EXCLUDED.badge_code,
  sort_order = EXCLUDED.sort_order,
  published_at = EXCLUDED.published_at,
  updated_by = EXCLUDED.updated_by,
  updated_at = EXCLUDED.updated_at,
  deleted_at = NULL
;

COMMIT;
