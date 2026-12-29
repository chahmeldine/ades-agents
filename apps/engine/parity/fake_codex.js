// Faux « codex exec » pour comparer les deux moteurs : il répond selon le rôle lu dans la demande, toujours pareil.
const fs = require('fs')
const out = process.argv[process.argv.indexOf('-o') + 1]
const prompt = fs.readFileSync(0, 'utf-8')
const asked = prompt.split('\n\n---\n').slice(1).join('\n\n---\n') // ce qui suit les consignes
const done = tool => asked.includes(`"tool":"${tool}"`) || asked.includes(`"tool": "${tool}"`)
const call = (tool, args) => JSON.stringify({ tool, args })
const final = text => JSON.stringify({ final: text })

let answer = final('rien')
if (prompt.includes('Tu es FIVE-Juge')) {
  answer = final(JSON.stringify({ criteria: [{ id: 'ton', verdict: 'PASS', evidence: 'lu dans hello.md' }] }))
} else if (prompt.includes('Tu VÉRIFIES')) {
  answer = done('read_file') ? final('{"ok":true,"reason":"conforme"}') : call('read_file', { path: 'hello.md' })
} else if (prompt.includes('Tu es FOURTH-Producteur')) {
  const redo = prompt.includes('Refusé à la vérification')
  const bad = asked.includes('RATE') && !redo
  if (!done('write_file')) answer = call('write_file', { path: 'hello.md', content: bad ? 'salut' : 'bonjour à tous, voir {{hello.md#titre}}' })
  else if (!done('set_fact')) answer = call('set_fact', { path: 'hello.md', name: 'titre', value: 'Accueil' })
  else answer = final('hello.md est écrit.')
} else if (prompt.includes('Tu es TWO-')) {
  if (!done('list_space_files')) answer = call('list_space_files', { space: 'coding' })
  else if (!done('delegate')) answer = call('delegate', { space: 'coding', task: 'Écris hello.md, un mot d’accueil.' })
  else answer = final('C’est confié et fait.')
} else if (/Tu es THREE-[^.]*, chef du Space/.test(prompt)) {
  if (asked.includes('QUESTION') && !asked.includes("Précision de l'utilisateur")) answer = call('ask_human', { question: 'Quel ton veux-tu ?' })
  else if (asked.includes('SEULEMENT REPONDRE')) answer = done('list_files') ? final('Il y a des fichiers.') : call('list_files', {})
  else answer = call('delegate_fourth', {
    task: asked.includes('RATE') ? 'RATE : écris hello.md avec bonjour' : 'Écris hello.md avec bonjour',
    expected: ['hello.md'],
    criteria: [{ id: 'mot', requirement: 'contient bonjour', check: { type: 'contains', path: 'hello.md', value: 'bonjour' } }, { id: 'ton', requirement: 'ton aimable' }],
  })
}
fs.writeFileSync(out, answer)
process.stdout.write(JSON.stringify({ type: 'turn.completed', usage: { input_tokens: 10, output_tokens: 5 } }) + '\n')
