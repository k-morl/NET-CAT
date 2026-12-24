#!/usr/bin/env bash
# NET-CAT 引擎构建脚本（纯 JDK，无第三方依赖）
set -e
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
JAVA_HOME="${JAVA_HOME:-/e/jdk21/jdk-21.0.12.1+1}"
"$JAVA_HOME/bin/javac" -encoding UTF-8 -d "$ROOT/build/classes" $(find "$ROOT/src/main/java" -name '*.java')
echo "编译完成: $ROOT/build/classes"
