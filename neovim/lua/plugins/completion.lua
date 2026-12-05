-- En mode insertion, <C-Space> affiche les suggestions à la demande.
-- La ligne de commande conserve les réglages par défaut de LazyVim.
return {
  {
    "saghen/blink.cmp",
    opts = {
      completion = {
        -- Masquer le menu en insertion sans couper les déclencheurs partagés avec `:`.
        menu = {
          auto_show = false,
        },
        -- Pas d'aperçu en ligne ni de documentation surgissante.
        ghost_text = {
          enabled = false,
        },
        documentation = {
          auto_show = false,
        },
      },
    },
  },
}
