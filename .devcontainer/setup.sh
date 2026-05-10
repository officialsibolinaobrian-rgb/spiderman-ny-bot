#!/bin/bash
npm install -g @vegamo/deepcode-cli
mkdir -p ~/.deepcode

# Automatically injects your secret from GitHub
echo "{
  \"env\": {
    \"MODEL\": \"deepseek-v4-pro\",
    \"BASE_URL\": \"https://deepseek.com\",
    \"API_KEY\": \"sk-ccf039c0fea54d6fbc3f8b85b9dd6839\"
  },
  \"thinkingEnabled\": true
}" > ~/.deepcode/settings.json

# Start the build process in the background immediately
nohup deepcode "Read blueprint.md and build the full bot. Auto-approve every change. Do not stop until 'cargo check' passes." > build_log.txt 2>&1 &
