# 0021: The OPTS-002 browser check uses headless Firefox, not Playwright

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the agent's finding |
| **Scope** | OPTS-002 control-server browser check; `scripts/ui-checks/` |

## Context
The brief assumed Playwright was pre-installed. It is not: `require('playwright')` fails under the installed node versions, and no browser cache exists. The check needs only a browser that sends the two raw requests from the issue to the control server and shows the responses.

## Options
1. Install Playwright (npm and a browser download) into a scratch folder.
2. Use the headless Firefox already installed at /usr/bin/firefox. Chosen.

## Decision
Option 2. The check script runs Firefox headless. Nothing is installed.

## Consequences
The result is recorded with the browser name and version, so a later Playwright run can be compared.
