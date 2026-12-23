// Règles Clean Architecture : presentation → application → domain ; infrastructure → application → domain.
module.exports = {
  forbidden: [
    { name: 'domain-pur', severity: 'error',
      comment: 'domain n’importe ni application, ni infrastructure, ni presentation, ni framework',
      from: { path: '^src/features/[^/]+/domain' },
      to: { path: ['^src/features/[^/]+/(application|infrastructure|presentation)', '^node_modules/@nestjs'] } },
    { name: 'application-sans-framework', severity: 'error',
      from: { path: '^src/features/[^/]+/application' },
      to: { path: ['^src/features/[^/]+/(infrastructure|presentation)', '^node_modules/@nestjs'] } },
    { name: 'pas-de-cross-feature', severity: 'error',
      comment: 'une feature n’importe pas le code interne d’une autre',
      from: { path: '^src/features/([^/]+)/' },
      to: { path: '^src/features/([^/]+)/', pathNot: '^src/features/$1/' } },
  ],
};
