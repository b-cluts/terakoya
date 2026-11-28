#!/bin/sh
# Tries the sign-in door on this machine: the site behind a sign-in proxy,
# with a stand-in sign-in service where GitLab will one day be.
#
#   tools/try-signin.sh          start it, and say where it is
#   tools/try-signin.sh stop     take it down
#
#   browser -> proxy (oauth2-proxy) -> site
#                 \-> stand-in sign-in service (Dex), in GitLab's place
#
# The site itself is not reachable from outside the pod, as it will not be
# on the cluster: the proxy is the only door. tools/signin-check.py drives a
# browser through it.
#
# Needs podman, and the x86 site image:  ARCH=amd64 tools/build-image.sh site
#
# Everything here is for trying only. The passwords and secrets below are
# written in a public file and must never guard anything real.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/server/Cargo.toml" | head -n 1)"
SITE_IMAGE="${SITE_IMAGE:-localhost/terakoya:$VERSION-amd64}"
# The same versions deploy/signin/ runs, here in their x86 form.
PROXY_IMAGE="quay.io/oauth2-proxy/oauth2-proxy@sha256:01da265f8e371e6d3043b97829e171f3e4d53f9dc3817be15fb4fc29c92fe2a6"  # v7.15.6
DEX_IMAGE="ghcr.io/dexidp/dex@sha256:bdf1b97afc58a4b5696348d9f15f02654688a9620cf4ca510ff36fcbbf54a86e"  # v2.41.1

POD=terakoya-signin
DOOR=127.0.0.1:8138      # where the browser goes
ISSUER=127.0.0.1:5556    # the stand-in; the browser is sent here to sign in

podman pod rm -f "$POD" >/dev/null 2>&1 || true
[ "${1:-}" = stop ] && exit 0

work="$(mktemp -d)"
cat > "$work/dex.yaml" <<DEX
issuer: http://$ISSUER/dex
storage: {type: memory}
web: {http: 0.0.0.0:5556}
oauth2: {skipApprovalScreen: true}
staticClients:
  - id: terakoya
    name: the terakoya
    secret: stand-in-client-secret
    redirectURIs: ["http://$DOOR/oauth2/callback"]
enablePasswordDB: true
# Two students. The password of each is: password
staticPasswords:
  - email: hana@example.org
    username: hana
    userID: "1001"
    hash: "\$2a\$10\$2b2cU8CPhOTaGrs1HRQuAueS7JTT5ZHsHSzYiFPm1leZck7Mc8T4W"
  - email: taro@example.org
    username: taro
    userID: "1002"
    hash: "\$2a\$10\$2b2cU8CPhOTaGrs1HRQuAueS7JTT5ZHsHSzYiFPm1leZck7Mc8T4W"
DEX
chmod 644 "$work/dex.yaml"

podman pod create --name "$POD" -p "$DOOR:4180" -p "$ISSUER:5556" >/dev/null

podman run -d --pod "$POD" --name "$POD-dex" -v "$work/dex.yaml":/etc/dex/dex.yaml:ro,Z \
    "$DEX_IMAGE" dex serve /etc/dex/dex.yaml >/dev/null

podman run -d --pod "$POD" --name "$POD-site" --read-only --cap-drop=all \
    -e TERAKOYA_USER_HEADER=X-Forwarded-User \
    -e TERAKOYA_NAME_HEADER=X-Forwarded-Preferred-Username,X-Forwarded-Email \
    `# ^ as in deploy/signin/site-behind-the-door.yaml` \
    -e TERAKOYA_SHIHAN_KEY=a-key-for-trying-sign-in-only \
    "$SITE_IMAGE" >/dev/null

# The proxy reads the stand-in's description of itself as it starts.
tries=0
until curl -fs "http://$ISSUER/dex/.well-known/openid-configuration" >/dev/null 2>&1; do
    tries=$((tries + 1))
    [ "$tries" -lt 50 ] || { echo "the stand-in did not come up: podman logs $POD-dex" >&2; exit 1; }
    python3 -c 'import time; time.sleep(0.2)'
done

# The door gets the very settings the cluster gives it (deploy/signin/
# settings.env), with only the addresses changed to this machine's, and
# cookie-secure off because this is plain http.
#
# STAND_IN=1 lays deploy/signin-stand-in/settings.env over them as well, to
# try the settings the stand-in uses on the cluster, where the door is told
# each of the stand-in's addresses by hand.
settings="--env-file $root/deploy/signin/settings.env"
extra=""
if [ "${STAND_IN:-}" = 1 ]; then
    settings="$settings --env-file $root/deploy/signin-stand-in/settings.env"
    extra="-e OAUTH2_PROXY_LOGIN_URL=http://$ISSUER/dex/auth
           -e OAUTH2_PROXY_REDEEM_URL=http://$ISSUER/dex/token
           -e OAUTH2_PROXY_OIDC_JWKS_URL=http://$ISSUER/dex/keys"
fi
# shellcheck disable=SC2086
podman run -d --pod "$POD" --name "$POD-proxy" --read-only --cap-drop=all \
    $settings \
    -e OAUTH2_PROXY_CLIENT_ID=terakoya \
    -e OAUTH2_PROXY_CLIENT_SECRET=stand-in-client-secret \
    -e OAUTH2_PROXY_COOKIE_SECRET=0123456789abcdef0123456789abcdef \
    -e OAUTH2_PROXY_OIDC_ISSUER_URL="http://$ISSUER/dex" \
    -e OAUTH2_PROXY_REDIRECT_URL="http://$DOOR/oauth2/callback" \
    -e OAUTH2_PROXY_UPSTREAMS=http://127.0.0.1:8000 \
    -e OAUTH2_PROXY_COOKIE_SECURE=false \
    $extra \
    "$PROXY_IMAGE" >/dev/null

echo "the door:        http://$DOOR"
echo "sign in as:      hana@example.org or taro@example.org, password: password"
echo "the shihan key:  a-key-for-trying-sign-in-only"
echo "stop it with:    tools/try-signin.sh stop"
