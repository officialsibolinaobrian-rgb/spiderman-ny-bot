#!/bin/bash

# 1. Install DeepCode CLI globally
npm install -g @vegamo/deepcode-cli

# 2. Create the configuration directory
mkdir -p ~/.deepcode

# 3. Securely inject your DEEPSEEK_API_KEY from GitHub Secrets
# Ensure you have added DEEPSEEK_API_KEY to your Repo Settings -> Secrets -> Codespaces
echo "{
  \"env\": {
    \"MODEL\": \"deepseek-v4-pro\",
    \"BASE_URL\": \"https://deepseek.com\",
    \"API_KEY\": \"sk-f8a19ab478d243818ec25ea0e0640e83\"
  },
  \"thinkingEnabled\": true,
  \"reasoningEffort\": \"max\"
}" > ~/.deepcode/settings.json

# 4. Initiate the 'Fire and Forget' build
# nohup keeps the process running even if you close the browser tab
nohup deepcode "Read blueprint.md and execute the full build. Auto-approve all edits. Ensure 'cargo check' passes for all phases." > build_log.txt 2>&1 &

echo "✅ Environment configured. DeepCode is now building based on blueprint.md."
echo "Check progress anytime with: tail -f build_log.txt"
