# Agents — aidaxuesheng customer-managed edge (cloud.production)

Deployment kit for serving the Agents PC/H5 **cloud** production bundles
for the OEM binding `aidaxuesheng` on `aidaxuesheng.com`
(OEM_DEPLOYMENT_SPEC.md §2.1/§3/§4: the binding is declared in
`etc/oem/aidaxuesheng/oem.json`; the catalog default is `birdcoder`, so a
release build MUST pass `--oem-domain aidaxuesheng.com` explicitly —
the catalog default is never a release input).

| Name | Role | Served by |
| --- | --- | --- |
| `https://chat.aidaxuesheng.com` | Page edge (both HTTP and HTTPS, no redirect) | This kit: nginx adaptive PC/H5 static edge |
| `http://chat.aidaxuesheng.com` | Same page edge over plain HTTP | This kit (first-class entry point alongside HTTPS) |
| `https://api.aidaxuesheng.com` | Platform API gateway (HTTP + HTTPS) | `sdkwork-api-cloud-gateway` production container (host port 3913); its nginx edge (`/etc/nginx/conf.d/api-aidaxuesheng.conf`, reference copy in `nginx/conf.d/`) is gateway-owned and only verified by this kit |
| `aidaxuesheng.com`, `www.aidaxuesheng.com` | Existing education site | Untouched by this kit (covered by the same wildcard certificate) |

Device class on `chat.*` decides the surface (SDKWORK_DEPLOY_SPEC.md
§8.1 / NGINX_SPEC.md §7): desktop UA → PC bundle
(`apps/sdkwork-agents-pc/dist/cloud/prod`), mobile UA /
`Sec-CH-UA-Mobile: ?1` → H5 bundle
(`apps/sdkwork-agents-h5/dist/cloud/prod`). There is no per-surface
hostname. Both `:80` and `:443` answer on `chat.*` with no redirect
between them.

> Edge-process note: `NGINX_SPEC.md` §0 makes `sdkwork-webserver` the
> canonical public edge for SDKWork domains. This host's live edge is the
> pre-existing stock-nginx customer-managed pattern (shared with the
> education site, the gateway `api.*` edge, `platform.*`, and `admin.*`),
> so this kit ships the nginx-dialect files that host already runs, with
> the same Adaptive Web emission (maps, named locations, dispatch) and
> the same `/etc/sdkwork/certs/<coverage-key>/` certificate contract.
> The repository-canonical `deployments/webserver/nginx.cloud.production.conf`
> sidecar remains the `sdkwork-webserver` dialect artifact.

## Build (enhanced: typecheck included, OEM env as build input)

```bash
cd sdkwork-agents
node ../sdkwork-specs/tools/oem-build-context.mjs --root . --oem-domain aidaxuesheng.com
node ../sdkwork-specs/tools/oem-build-context.mjs --root . --oem-domain aidaxuesheng.com --check
node ../sdkwork-specs/tools/build-browser-client.mjs --root . --architecture pc \
  --environment prod --deployment-profile cloud --oem-domain aidaxuesheng.com
node ../sdkwork-specs/tools/build-browser-client.mjs --root . --architecture h5 \
  --environment prod --deployment-profile cloud --oem-domain aidaxuesheng.com
```

The build consumes the domain-named OEM surface-config files
(`etc/oem/aidaxuesheng/config/aidaxuesheng.com/aidaxuesheng.com.sdkwork-agents-{pc,h5}.cloud.production.env`)
and produces `runtime-env.json` documents that record
`SDKWORK_OEM=aidaxuesheng`, `SDKWORK_OEM_BINDING_SHA256`, and the single
production API origin `https://api.aidaxuesheng.com`. No post-build
rebind step exists or is permitted (OEM_SURFACE_CONFIG_SPEC.md §5).

## Deploy + regression (one command)

```bash
bash deployments/webserver/customer-managed/aidaxuesheng/deploy-agents-cloud.sh
# or, with bundles already built by the commands above:
bash deployments/webserver/customer-managed/aidaxuesheng/deploy-agents-cloud.sh --skip-build
```

The script verifies the bundles and OEM identity, stages a checksummed
artifact on `ubuntu@api.aidaxuesheng.com` (key-based SSH), backs up the
outgoing web roots to
`/opt/deploy/sdkwork-agents/rollback/web-pre-<stamp>/`, swaps
`/usr/share/sdkwork/agents/web/{pc,h5}` wholesale, retains recent hashed
chunks (`deployments/webserver/retain-adaptive-web-assets.sh`), installs
the nginx files below, runs `nginx -t`, reloads, and smokes HTTP+HTTPS,
PC/H5 dispatch, and `runtime-env.json`. Rollback = restore the
`web-pre-<stamp>` web roots and reload nginx.

nginx install map (additive; no other site on the edge is touched):

| Kit file | Server path |
| --- | --- |
| `nginx/conf.d/00-sdkwork-agents-adaptive.conf` | `/etc/nginx/conf.d/00-sdkwork-agents-adaptive.conf` |
| `nginx/sites-enabled/agents-chat-aidaxuesheng.conf` | `/etc/nginx/sites-enabled/agents-chat-aidaxuesheng.conf` |
| `nginx/conf.d/api-aidaxuesheng.conf` | `/etc/nginx/conf.d/api-aidaxuesheng.conf` (reference; installed only if missing — the live edge is gateway-owned) |
| `nginx/snippets/sdkwork-agents/*.conf` | `/etc/nginx/snippets/sdkwork-agents/` |

## Certificates (wildcard, Let's Encrypt)

One shared wildcard certificate covers every `*.aidaxuesheng.com` host
(`api.*`, `chat.*`, `platform.*`, `admin.*`, apex):

- Coverage key: `aidaxuesheng.com` (CERTIFICATE_SPEC.md §3.2)
- Inventory: `/etc/sdkwork/certs/aidaxuesheng.com/{cert,chain,fullchain,privkey}.pem`
  (symlinks into `versions/<generation>/`, `current` pointer)
- Let's Encrypt lineage: `aidaxuesheng-com-wildcard`, DNS-01 issuance;
  renewal republishes via
  `/etc/letsencrypt/renewal-hooks/deploy/sdkwork-aidaxuesheng-wildcard.sh`

Check on the server:

```bash
sudo openssl x509 -in /etc/sdkwork/certs/aidaxuesheng.com/fullchain.pem \
  -noout -subject -issuer -dates -ext subjectAltName
sudo /opt/source/sdkwork-space/sdkwork-specs/bin/cert-verify.sh \
  --certs-root /etc/sdkwork/certs --require-wildcard || true
```

If the wildcard pair is missing/expired, re-issue by DNS-01 (requires a
DNSPod API token with TXT-write rights on `aidaxuesheng.com`; the token
is a host secret under `/etc/sdkwork/certs/_acme/dns/`, never committed):

```bash
sudo certbot certonly --dns-tencentcloud --dns-tencentcloud-credentials /etc/sdkwork/certs/_acme/dns/tencentcloud.secret \
  -d '*.aidaxuesheng.com' -d aidaxuesheng.com \
  --cert-name aidaxuesheng-com-wildcard \
  --email <ops-email> --agree-tos --non-interactive
# then run the publish hook (or wait for the renewal that invokes it):
sudo /etc/letsencrypt/renewal-hooks/deploy/sdkwork-aidaxuesheng-wildcard.sh
sudo nginx -t && sudo systemctl reload nginx
```

## DNS (manual, operator-owned)

Point both names at the server's public IPv4 (currently
`43.142.122.230`; confirm with the cloud console before publishing):

| Type | Host | Value | Purpose |
| --- | --- | --- | --- |
| A | `chat.aidaxuesheng.com` | `43.142.122.230` | Agents PC/H5 page edge (this kit) |
| A | `api.aidaxuesheng.com` | `43.142.122.230` | Platform API gateway (chat bundles call this origin cross-origin) |
| TXT | `_acme-challenge.aidaxuesheng.com` | (certbot prints the value) | Only during wildcard issuance/renewal via DNS-01 |

Until DNS publishes, the edge is verified with
`curl --resolve chat.aidaxuesheng.com:443:<public-ip> https://chat.aidaxuesheng.com/`
(and the `:80` equivalent), which is exactly what the deploy script's
smoke steps do.
