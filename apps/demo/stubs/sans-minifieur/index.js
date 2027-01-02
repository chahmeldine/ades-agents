// @turbodocx/html-to-docx déclare ce minifieur sans jamais le charger, et toutes ses versions publiées
// ont des failles sans correctif. Ce module vide le remplace ; un chargement imprévu échouerait clairement.
exports.minify = () => { throw new Error("minifieur HTML retiré d’ADES SYSTEM"); };
