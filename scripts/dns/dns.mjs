#!/usr/bin/env node
// dns.mjs — gestion DNS en CLI (sous-domaines uniquement). Lancer via scripts/dns.sh,
// qui injecte O2SWITCH_CPANEL_HOST / _USER / _TOKEN depuis Infisical (/_dns).
//
//   dns.sh list   --domain exemple.com
//   dns.sh upsert --domain exemple.com --type CNAME --name app --value cname.vercel-dns.com [--ttl 300] [--apply]
//   dns.sh delete --domain exemple.com --type CNAME --name app [--apply]
//
// Sans --apply : simulation, rien n'est écrit.

import { parseArgs } from "node:util";
import { createCpanelProvider, runDelete, runList, runUpsert } from "./lib.mjs";

const USAGE = "Usage : dns.sh <list|upsert|delete> --domain D [--type T --name N --value V --ttl S] [--apply]";

async function main() {
  const [command, ...rest] = process.argv.slice(2);
  const { values } = parseArgs({
    args: rest,
    options: {
      domain: { type: "string" }, type: { type: "string" }, name: { type: "string" },
      value: { type: "string" }, ttl: { type: "string" }, apply: { type: "boolean", default: false },
    },
  });
  if (!command || !values.domain) throw new Error(USAGE);

  const { O2SWITCH_CPANEL_HOST: host, O2SWITCH_CPANEL_USER: user, O2SWITCH_CPANEL_TOKEN: token } = process.env;
  if (!host || !user || !token) {
    throw new Error("O2SWITCH_CPANEL_HOST / _USER / _TOKEN manquants (lancer via scripts/dns.sh).");
  }
  const provider = createCpanelProvider({ host, user, token });
  const input = { domain: values.domain, type: values.type, name: values.name, value: values.value, ttl: values.ttl };

  if (command === "list") console.log(await runList(provider, values.domain));
  else if (command === "upsert") console.log(await runUpsert(provider, input, { apply: values.apply }));
  else if (command === "delete") console.log(await runDelete(provider, input, { apply: values.apply }));
  else throw new Error(USAGE);
}

main().catch((err) => {
  console.error(`❌  ${err.message}`);
  process.exit(1);
});
