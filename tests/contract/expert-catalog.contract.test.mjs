/**
 * Contract tests for the expert catalog seed pipeline: the authored catalog
 * shape, deterministic rendering, persona body extraction and manifest
 * checksums. The static gate (`scripts/verify-expert-catalog.mjs`) covers the
 * committed files; these tests cover the generator itself.
 */
import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { describe, it } from 'node:test'
import { fileURLToPath } from 'node:url'
import {
  LOCALE_SEEDS,
  expertAgentId,
  personaBody,
  readCatalog,
  renderAll,
  renderSeedManifest,
} from '../../scripts/generate-expert-seeds.mjs'

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')
const marketSeed = readFileSync(
  path.join(repoRoot, 'database/seeds/common/004_expert_market.sql'),
  'utf8',
)

describe('expert catalog seeds', () => {
  const catalog = readCatalog()

  it('reads the 410-expert, 24-division, multi-team catalog', () => {
    assert.equal(catalog.experts.length, 410)
    assert.equal(catalog.taxonomy.divisions.length, 24)
    // Teams grow with the product; the floor keeps a truncated catalog failing.
    assert.ok(catalog.teams.length >= 5, `expected at least 5 teams, got ${catalog.teams.length}`)
    // Every division the taxonomy declares must offer at least one team, so an
    // operator never lands on an empty expert-team view.
    const covered = new Set(catalog.teams.map(team => team.divisionCode).filter(Boolean))
    for (const division of catalog.taxonomy.divisions) {
      assert.ok(covered.has(division.code), `no team covers ${division.code}`)
    }
    assert.equal(new Set(catalog.experts.map(expert => expert.slug)).size, 410)
  })

  it('renders deterministically', () => {
    assert.deepEqual(renderAll(), renderAll())
  })

  it('derives numeric row ids from catalog keys, not array order', () => {
    const baseline = renderAll(catalog)
    const reordered = renderAll({
      ...catalog,
      experts: [...catalog.experts].reverse(),
      taxonomy: {
        ...catalog.taxonomy,
        divisions: [...catalog.taxonomy.divisions].reverse(),
      },
      teams: [...catalog.teams].reverse(),
    })
    const idByRow = (files, table) => new Map(
      files
        .flatMap(file => file.content.split(`INSERT INTO ${table} (`).slice(1))
        .map(block => {
          const match = block.match(/^[\s\S]*?\) VALUES \(\n  (\d+),([\s\S]*?)\n\)\nON CONFLICT/u)
          assert.ok(match, `${table} row could not be parsed`)
          return [match[2], match[1]]
        }),
    )
    for (const table of ['ai_agent', 'ai_agent_version', 'ai_expert_persona', 'ai_expert_translation']) {
      assert.deepEqual(
        [...idByRow(reordered, table)].sort(),
        [...idByRow(baseline, table)].sort(),
        `${table} ids must not depend on catalog iteration order`,
      )
    }
  })

  it('renders one default-locale seed and two locale seeds', () => {
    const files = renderAll()
    assert.deepEqual(files.map(file => file.relative), [
      'common/003_expert_catalog.sql',
      LOCALE_SEEDS['zh-CN'],
      LOCALE_SEEDS['en-US'],
    ])
    for (const file of files) {
      assert.ok(file.content.startsWith('-- SDKWork expert catalog'))
      assert.ok(file.content.includes('COMMIT;'))
    }
  })

  it('seeds the default-locale base and the per-locale translation rows', () => {
    const files = renderAll()
    const common = files.find(file => file.relative === 'common/003_expert_catalog.sql').content
    const zh = files.find(file => file.relative === LOCALE_SEEDS['zh-CN']).content
    const en = files.find(file => file.relative === LOCALE_SEEDS['en-US']).content

    // The base row carries the default-locale display, never the last locale.
    for (const division of catalog.taxonomy.divisions) {
      assert.ok(common.includes(`'expert-${division.code}', '${division.name}'`), `${division.code} base name`)
    }
    for (const expert of catalog.experts) {
      assert.ok(common.includes(`'${expert.name}'`), `${expert.slug} default name`)
    }
    assert.ok(common.includes('team_id, category_code, name, name_en, description'))

    const count = (text, pattern) => (text.match(pattern) ?? []).length
    for (const [locale, sql] of [['zh-CN', zh], ['en-US', en]]) {
      assert.equal(count(sql, /INSERT INTO ai_agent_category_translation \(/gu), catalog.taxonomy.divisions.length)
      assert.equal(count(sql, /INSERT INTO ai_expert_translation \(/gu), catalog.experts.length * 2)
      assert.equal(count(sql, /UPDATE ai_agent SET/gu), 0, `${locale} must not overwrite the base display`)
      assert.equal(count(sql, /UPDATE ai_agent_category SET/gu), 0, `${locale} must not overwrite the category base`)
    }
    // A team's authored division is persisted; the cross-division builtin teams
    // stay nullable instead of being assigned an invented division.
    for (const team of catalog.teams) {
      const expected = team.divisionCode === undefined ? 'NULL' : `'expert-${team.divisionCode}'`
      assert.ok(common.includes(`'${team.id}', ${expected}, '${team.name}'`), `${team.id} category`)
    }
  })

  it('upserts the catalog manifest so moved divisions and roster versions converge', () => {
    const common = renderAll().find(file => file.relative === 'common/003_expert_catalog.sql').content
    const agentUpsert = common.match(/INSERT INTO ai_agent \([\s\S]*?ON CONFLICT \(tenant_id, agent_id\) DO UPDATE SET[\s\S]*?\n;/u)
    assert.ok(agentUpsert, 'missing ai_agent upsert')
    assert.match(agentUpsert[0], /\n  manifest_json = EXCLUDED\.manifest_json,/u)
    const versionUpsert = common.match(/INSERT INTO ai_agent_version \([\s\S]*?ON CONFLICT \(tenant_id, organization_id, agent_id, version_id\) DO UPDATE SET[\s\S]*?\n;/u)
    assert.ok(versionUpsert, 'missing ai_agent_version upsert')
    assert.match(versionUpsert[0], /\n  manifest_json = EXCLUDED\.manifest_json,/u)
  })

  it('strips the persona frontmatter from the seeded body', () => {
    assert.equal(personaBody('---\nname: X\n---\n\n# Body\n\ntext\n'), '# Body\n\ntext')
    assert.throws(() => personaBody('no frontmatter'))
  })

  it('adds both locale seeds to the manifest with matching checksums', () => {
    const files = renderAll()
    const base = JSON.stringify({
      schemaVersion: 1,
      i18nVersion: '1.5.0',
      localeSets: {
        'zh-CN': { version: '1.5.0', checksum: 'sha256:x', files: ['locales/zh-CN/001_agent_catalog_display.sql'] },
        'en-US': { version: '1.5.0', checksum: 'sha256:y', files: ['locales/en-US/001_agent_catalog_display.sql'] },
      },
      profiles: { standard: { common: ['001_bootstrap.sql'], locales: { 'zh-CN': [], 'en-US': [] } } },
    })
    const once = renderSeedManifest(base, files, () => '')
    const twice = renderSeedManifest(once, files, () => '')
    assert.equal(once, twice)
    const manifest = JSON.parse(once)
    assert.equal(manifest.i18nVersion, '1.7.0')
    assert.ok(manifest.profiles.standard.common.includes('003_expert_catalog.sql'))
    for (const locale of Object.keys(LOCALE_SEEDS)) {
      assert.ok(manifest.profiles.standard.locales[locale].includes('002_expert_catalog.sql'))
      assert.ok(manifest.localeSets[locale].files.includes(LOCALE_SEEDS[locale]))
      assert.match(manifest.localeSets[locale].checksum, /^sha256:[0-9a-f]{64}$/u)
    }
  })

  it('rejects a catalog whose expert count is wrong', () => {
    const directory = mkdtempSync(path.join(tmpdir(), 'expert-catalog-'))
    try {
      const file = path.join(directory, 'catalog.json')
      writeFileSync(file, JSON.stringify({ schemaVersion: '1.0.0', taxonomy: { divisions: [] }, experts: [], teams: [] }))
      assert.throws(() => readCatalog(file), /expected 410 experts/u)
    } finally {
      rmSync(directory, { recursive: true, force: true })
    }
  })

  it('seeds one market profile per expert with division-local sort order', () => {
    const divisionPosition = new Map()
    for (const expert of catalog.experts) {
      const expected = divisionPosition.get(expert.divisionCode) ?? 0
      divisionPosition.set(expert.divisionCode, expected + 1)
      const match = marketSeed.match(
        new RegExp(
          `'${expertAgentId(expert.slug)}',\\s*(\\d+),\\s*(?:NULL|'[a-z][a-z0-9-]*'),\\s*(\\d+),\\s*TIMESTAMPTZ`,
          'u',
        ),
      )
      assert.ok(match, `missing market profile for ${expert.slug}`)
      assert.ok(Number(match[1]) > 0, `usage count for ${expert.slug} must be positive`)
      assert.equal(Number(match[2]), expected, `sort order for ${expert.slug}`)
    }
    assert.equal(
      (marketSeed.match(/INSERT INTO ai_expert_profile \(/gu) ?? []).length,
      catalog.experts.length,
    )
  })

  it('seeds the curated collections of three real catalog experts', () => {
    const codes = [
      'collection-admissions',
      'collection-employment',
      'collection-learning',
      'collection-interview',
      'collection-practice',
      'collection-k12-foundation',
      'collection-k12-science',
      'collection-k12-humanities',
      'collection-university-stem',
      'collection-university-professional',
      'collection-engineering-practice',
      'collection-k12-growth',
      'collection-k12-competition',
      'collection-k12-language-science',
      'collection-k12-learning-support',
      'collection-university-science',
      'collection-university-humanities',
      'collection-university-research',
      'collection-university-business',
      'collection-career-exams',
      'collection-career-workplace',
      'collection-career-industry',
      'collection-career-diverse',
      'collection-primary-core',
      'collection-primary-science',
      'collection-primary-reading',
      'collection-primary-to-middle',
      'collection-junior-core',
      'collection-junior-science',
      'collection-junior-humanities',
      'collection-junior-tech-health',
      'collection-ecommerce',
      'collection-content',
      'collection-investment',
      'collection-legal',
      'collection-smallbusiness',
      'collection-data',
      'collection-engineering',
      'collection-quality',
      'collection-ai',
      'collection-growth',
      'collection-people',
      'collection-supply',
    ]
    const slugs = new Set(catalog.experts.map(expert => expert.slug))

    const collectionBlocks = marketSeed
      .split('INSERT INTO ai_expert_collection (')
      .slice(1)
    assert.equal(collectionBlocks.length, codes.length)
    for (const block of collectionBlocks) {
      const collectionCode = block.match(/'(collection-[a-z][a-z0-9-]*)'/u)?.[1]
      const coverKey = block.match(/, '([a-z][a-z0-9-]*)',\r?\n/u)?.[1]
      assert.ok(codes.includes(collectionCode), `unexpected collection ${collectionCode}`)
      assert.equal(
        coverKey,
        collectionCode.replace('collection-', ''),
        `${collectionCode} coverKey must equal the collection code suffix`,
      )
    }

    const itemBlocks = marketSeed
      .split('INSERT INTO ai_expert_collection_item (')
      .slice(1)
    assert.equal(itemBlocks.length, codes.length * 3)
    for (const block of itemBlocks) {
      const collectionCode = block.match(/'(collection-[a-z][a-z0-9-]*)'/u)?.[1]
      const agentId = block.match(/'(agent\.expert\.[a-z0-9.-]+)'/u)?.[1]
      assert.ok(codes.includes(collectionCode), `unknown collection ${collectionCode}`)
      assert.ok(
        agentId && slugs.has(agentId.replace('agent.expert.', '')),
        `unknown collection member ${agentId}`,
      )
    }
  })
})
