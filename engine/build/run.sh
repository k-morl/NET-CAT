#!/usr/bin/env bash
# NET-CAT 引擎运行脚本：run.sh <命令> [参数...]
set -e
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
JAVA_HOME="${JAVA_HOME:-/e/jdk21/jdk-21.0.12.1+1}"
exec "$JAVA_HOME/bin/java" -Dfile.encoding=UTF-8 -cp "$ROOT/build/classes" net.cat.engine.Main "$@"
