#!/bin/sh
cd "$(dirname "$0")" || exit 1
command -v python3 >/dev/null || { echo "Falta Python 3. Instálalo y vuelve a intentar."; exit 1; }
exec python3 instalar.py --quita "$@"
