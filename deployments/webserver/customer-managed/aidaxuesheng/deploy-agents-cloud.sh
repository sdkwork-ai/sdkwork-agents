#!/usr/bin/env bash
# Deploy Agents cloud.production PC/H5 bundles + the chat.aidaxuesheng.com
# page edge to the aidaxuesheng server (chat.* serves the adaptive PC/H5
# pages; api.aidaxuesheng.com is the platform gateway edge owned by
# sdkwork-api-cloud-gateway and is verified here, not overwritten).
#
# OEM: --oem-domain aidaxuesheng.com for every build step (never the
# catalog default). The bundles must record SDKWORK_OEM=aidaxuesheng, the
# binding digest, and the single production API origin
# https://api.aidaxuesheng.com in runtime-env.json; a post-build rebind is
# forbidden (OEM_SURFACE_CONFIG_SPEC.md §5).
#
# Geometry: NGINX_SPEC.md §7 (Adaptive Web named-location PC/H5 dispatch),
# SDKWORK_DEPLOY_SPEC.md §8.1, CERTIFICATE_SPEC.md §3.4/§3.5 (customer-managed
# wildcard coverage key), OEM_DEPLOYMENT_SPEC.md §2.3. Both HTTP (:80) and
# HTTPS (:443) serve the app on the same names; there is no redirect.
#
# Prerequisite: the Let's Encrypt wildcard pair for *.aidaxuesheng.com at
# /etc/sdkwork/certs/aidaxuesheng.com/ (see README.md in this directory).
# The script refuses to reload nginx without a valid wildcard pair; it
# never falls back to a self-signed certificate.
#
# Usage:
#   bash deploy-agents-cloud.sh             # build (OEM) + deploy + smoke
#   bash deploy-agents-cloud.sh --skip-build
set -euo pipefail

KIT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "${KIT}/../../../.." && pwd)"
REMOTE="${REMOTE:-ubuntu@api.aidaxuesheng.com}"
PUBLIC_IP="${PUBLIC_IP:-43.142.122.230}"
OEM_DOMAIN="aidaxuesheng.com"
STAMP="$(date +%Y%m%d-%H%M%S)"
RELEASE_DIR="$(mktemp -d "/tmp/opencode/agents-aidaxuesheng-${STAMP}.XXXXXX")"
PC_DIST="${REPO}/apps/sdkwork-agents-pc/dist/cloud/prod"
H5_DIST="${REPO}/apps/sdkwork-agents-h5/dist/cloud/prod"

cd "${REPO}"
if [ "${1:-}" != "--skip-build" ]; then
  echo "[0/6] OEM build context + enhanced cloud production builds (typecheck on)"
  node ../sdkwork-specs/tools/oem-build-context.mjs --root . --oem-domain "${OEM_DOMAIN}"
  node ../sdkwork-specs/tools/build-browser-client.mjs --root . --architecture pc \
    --environment prod --deployment-profile cloud --oem-domain "${OEM_DOMAIN}"
  node ../sdkwork-specs/tools/build-browser-client.mjs --root . --architecture h5 \
    --environment prod --deployment-profile cloud --oem-domain "${OEM_DOMAIN}"
fi

echo "[1/6] verify local cloud production bundles (OEM aidaxuesheng binding baked in)"
for dist in "${PC_DIST}" "${H5_DIST}"; do
  [ -f "${dist}/index.html" ] || { echo "MISSING ${dist}/index.html (build first)"; exit 1; }
  [ -f "${dist}/runtime-env.json" ] || { echo "MISSING ${dist}/runtime-env.json"; exit 1; }
  [ -d "${dist}/assets" ] || { echo "MISSING ${dist}/assets"; exit 1; }
done
# Expected binding digest comes from the committed OEM surface-config
# manifest, never from a literal in this script.
EXPECTED_DIGEST="$(node -e '
  const m = require(process.argv[1]);
  process.stdout.write(m.oem.bindingSha256);
' "${REPO}/etc/oem/aidaxuesheng/config/aidaxuesheng.com/aidaxuesheng.com.manifest.json")"
node -e '
  const fs = require("node:fs");
  const digest = process.argv[3];
  for (const [k, p] of [["pc", process.argv[1]], ["h5", process.argv[2]]]) {
    const e = JSON.parse(fs.readFileSync(p + "/runtime-env.json", "utf8"));
    if (e.environment !== "production" || e.deploymentProfile !== "cloud" || e.profileId !== "cloud.production")
      throw new Error(k + " wrong runtime-env profile: " + JSON.stringify(e));
    if (e.SDKWORK_OEM !== "aidaxuesheng" || e.SDKWORK_OEM_BINDING_SHA256 !== digest)
      throw new Error(k + " OEM identity/digest mismatch: " + e.SDKWORK_OEM + "/" + e.SDKWORK_OEM_BINDING_SHA256);
    if (JSON.stringify(e.cloudApiBaseUrls) !== JSON.stringify(["https://api.aidaxuesheng.com"]))
      throw new Error(k + " API origin is not the OEM single origin: " + JSON.stringify(e.cloudApiBaseUrls));
    if (e.appApiBaseUrl !== "https://api.aidaxuesheng.com")
      throw new Error(k + " appApiBaseUrl mismatch: " + e.appApiBaseUrl);
  }
' "${PC_DIST}" "${H5_DIST}" "${EXPECTED_DIGEST}"
echo "OEM surface-config verified: etc/oem/aidaxuesheng/config/aidaxuesheng.com/aidaxuesheng.com.sdkwork-agents-pc.cloud.production.env"
echo "OEM surface-config verified: etc/oem/aidaxuesheng/config/aidaxuesheng.com/aidaxuesheng.com.sdkwork-agents-h5.cloud.production.env"

echo "[2/6] assemble release artifact"
mkdir -p "${RELEASE_DIR}/web/pc" "${RELEASE_DIR}/web/h5"
mkdir -p "${RELEASE_DIR}/nginx/conf.d" "${RELEASE_DIR}/nginx/snippets/sdkwork-agents"
cp -R "${PC_DIST}/." "${RELEASE_DIR}/web/pc/"
cp -R "${H5_DIST}/." "${RELEASE_DIR}/web/h5/"
cp "${KIT}/nginx/conf.d/00-sdkwork-agents-adaptive.conf" "${RELEASE_DIR}/nginx/conf.d/"
cp "${KIT}/nginx/conf.d/api-aidaxuesheng.conf" "${RELEASE_DIR}/nginx/conf.d/"
cp "${KIT}/nginx/sites-enabled/agents-chat-aidaxuesheng.conf" "${RELEASE_DIR}/nginx/conf.d/"
for f in edge-performance.conf adaptive-web.dispatch.conf adaptive-web.named-locations.conf; do
  cp "${KIT}/nginx/snippets/sdkwork-agents/${f}" "${RELEASE_DIR}/nginx/snippets/sdkwork-agents/${f}"
done
cp "${REPO}/deployments/webserver/retain-adaptive-web-assets.sh" "${RELEASE_DIR}/retain-adaptive-web-assets.sh"
( cd "${RELEASE_DIR}" && find web nginx retain-adaptive-web-assets.sh -type f -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS )
echo "artifact=${RELEASE_DIR}"
echo "files=$(wc -l < "${RELEASE_DIR}/SHA256SUMS")"

echo "[3/6] stage artifact on remote"
ssh -o BatchMode=yes "${REMOTE}" "mkdir -p ~/.deploy-staging/agents-chat-aidaxuesheng-${STAMP}"
tar -C "${RELEASE_DIR}" -cf - web nginx retain-adaptive-web-assets.sh SHA256SUMS \
  | ssh -o BatchMode=yes "${REMOTE}" "tar -C ~/.deploy-staging/agents-chat-aidaxuesheng-${STAMP} -xf -"

echo "[4/6] install web roots + chat nginx edge, verify wildcard cert + api edge, reload"
ssh -o BatchMode=yes "${REMOTE}" bash -s <<REMOTE_SCRIPT
set -euo pipefail
STAMP='${STAMP}'
STAGE="\${HOME}/.deploy-staging/agents-chat-aidaxuesheng-\${STAMP}"
WEB_ROOT=/usr/share/sdkwork/agents/web
ROLLBACK_ROOT=/opt/deploy/sdkwork-agents/rollback
CERT=/etc/sdkwork/certs/aidaxuesheng.com/fullchain.pem

# Wildcard gate (CERTIFICATE_SPEC §3.5): refuse without a valid pair whose
# SAN covers *.aidaxuesheng.com. Issue first (see README.md), then rerun.
if ! sudo openssl x509 -in "\${CERT}" -noout -checkend 2592000 >/dev/null 2>&1; then
  echo "CERT_MISSING_OR_EXPIRING \${CERT}" >&2
  exit 1
fi
SAN=\$(sudo openssl x509 -in "\${CERT}" -noout -ext subjectAltName 2>/dev/null || true)
case "\${SAN}" in
  *DNS:\*.aidaxuesheng.com*) ;;
  *) echo "CERT_NOT_WILDCARD \${CERT} SAN=\${SAN}" >&2; exit 1 ;;
esac

# The api.* edge belongs to sdkwork-api-cloud-gateway; verify, never overwrite.
grep -qs 'server_name api.aidaxuesheng.com' /etc/nginx/conf.d/api-aidaxuesheng.conf \
  || { echo "API_EDGE_MISSING /etc/nginx/conf.d/api-aidaxuesheng.conf" >&2; exit 1; }

sudo install -d -m 0755 /opt/deploy/logs "\${ROLLBACK_ROOT}" "\${WEB_ROOT}" \\
  /etc/nginx/snippets/sdkwork-agents /var/www/html

cd "\${STAGE}"
sha256sum -c SHA256SUMS >/dev/null

BACKUP="\${ROLLBACK_ROOT}/web-pre-\${STAMP}"
for surface in pc h5; do
  if [ -d "\${WEB_ROOT}/\${surface}" ]; then
    sudo install -d -m 0755 "\${BACKUP}/\${surface}"
    sudo cp -a "\${WEB_ROOT}/\${surface}/." "\${BACKUP}/\${surface}/"
  fi
done
echo "rollback backup: \${BACKUP}"

for surface in pc h5; do
  sudo install -d -m 0755 "\${WEB_ROOT}/\${surface}"
  sudo rsync -a --delete "\${STAGE}/web/\${surface}/" "\${WEB_ROOT}/\${surface}/"
done

# Retain recent content-hashed chunks (old tabs get 404-free assets, never
# the SPA index with the wrong MIME type).
WEB_ROOT="\${WEB_ROOT}" ROLLBACK_ROOT="\${ROLLBACK_ROOT}" \\
  sudo bash "\${STAGE}/retain-adaptive-web-assets.sh"

sudo install -m 0644 "\${STAGE}/nginx/conf.d/00-sdkwork-agents-adaptive.conf" \\
  /etc/nginx/conf.d/00-sdkwork-agents-adaptive.conf
# Reference copy of the gateway-owned api edge is installed only when the
# live file is missing; an existing edge is never overwritten by this kit.
if [ ! -f /etc/nginx/conf.d/api-aidaxuesheng.conf ]; then
  sudo install -m 0644 "\${STAGE}/nginx/conf.d/api-aidaxuesheng.conf" \\
    /etc/nginx/conf.d/api-aidaxuesheng.conf
fi
sudo install -m 0644 "\${STAGE}/nginx/conf.d/agents-chat-aidaxuesheng.conf" \\
  /etc/nginx/sites-enabled/agents-chat-aidaxuesheng.conf
for f in edge-performance.conf adaptive-web.dispatch.conf adaptive-web.named-locations.conf; do
  sudo install -m 0644 "\${STAGE}/nginx/snippets/sdkwork-agents/\${f}" \\
    "/etc/nginx/snippets/sdkwork-agents/\${f}"
done

sudo nginx -t
sudo systemctl reload nginx
printf '%s deploy=%s pc=%s h5=%s\n' "\$(date -Is)" "\${STAMP}" \\
  "\$(sudo find \${WEB_ROOT}/pc -type f | wc -l)" \\
  "\$(sudo find \${WEB_ROOT}/h5 -type f | wc -l)" \\
  | sudo tee -a /opt/deploy/logs/agents-deploy.log >/dev/null
echo "REMOTE_INSTALL_OK \${STAMP}"
REMOTE_SCRIPT

echo "[5/6] smoke test http and https on both names (strict TLS, resolve to public IP)"
for host in chat.aidaxuesheng.com api.aidaxuesheng.com; do
  for proto in http https; do
    path="/"
    [ "${host}" = "api.aidaxuesheng.com" ] && path="/healthz"
    code=$(curl -sS -o /dev/null -w '%{http_code}' --max-time 30 \
      --resolve "${host}:$( [ "${proto}" = https ] && echo 443 || echo 80 ):${PUBLIC_IP}" \
      "${proto}://${host}${path}")
    echo "${proto}://${host}${path} -> ${code}"
    [ "${code}" = "200" ]
  done
done

echo "[6/6] adaptive PC/H5 dispatch + runtime-env checks"
PC_TITLE="$(tr -d '\n' < "${PC_DIST}/index.html" | grep -oiE '<title>[^<]*' | head -1)"
H5_TITLE="$(tr -d '\n' < "${H5_DIST}/index.html" | grep -oiE '<title>[^<]*' | head -1)"
echo "expected PC title: ${PC_TITLE}"
echo "expected H5 title: ${H5_TITLE}"
probe() {
  local ua="$1" file="$2"
  curl -sS --max-time 15 --resolve "chat.aidaxuesheng.com:443:${PUBLIC_IP}" \
    -A "${ua}" "https://chat.aidaxuesheng.com/${file}" | tr -d '\n' | head -c 200000 || true
}
t=$(probe "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120 Safari/537.36" "" | grep -oiE '<title>[^<]*' | head -1 || true)
echo "desktop UA -> ${t}"
[ "${t}" = "${PC_TITLE}" ] || { echo "PC_DISPATCH_FAIL"; exit 1; }
t=$(probe "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148 Safari/604.1" "" | grep -oiE '<title>[^<]*' | head -1 || true)
echo "mobile UA  -> ${t}"
[ "${t}" = "${H5_TITLE}" ] || { echo "H5_DISPATCH_FAIL"; exit 1; }
for ua in "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120 Safari/537.36" \
          "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148 Safari/604.1"; do
  env_json=$(probe "${ua}" "runtime-env.json")
  printf '%s' "${env_json}" | grep -q '"deploymentProfile": *"cloud"' \
    || { echo "RUNTIME_ENV_NOT_CLOUD: ${env_json:0:160}"; exit 1; }
  printf '%s' "${env_json}" | grep -q '"cloudApiBaseUrls": *\[\ *"https://api\.aidaxuesheng\.com"\ *\]' \
    || { echo "RUNTIME_ENV_WRONG_API: ${env_json:0:160}"; exit 1; }
  printf '%s' "${env_json}" | grep -q '"SDKWORK_OEM": *"aidaxuesheng"' \
    || { echo "RUNTIME_ENV_WRONG_OEM: ${env_json:0:160}"; exit 1; }
done
echo "runtime-env.json cloud + api.aidaxuesheng.com single origin + OEM aidaxuesheng OK"
echo "DEPLOY_AND_REGRESSION_OK ${STAMP}"
