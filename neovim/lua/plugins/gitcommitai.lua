return {
  {
    "chmouel/gitcommitai.nvim",
    ft = "gitcommit",
    opts = {
      models = { "deepseek:deepseek-flash" },
      role = "gitcommit",
      autocommit = false,
      whitespace_only_commit_message = {
        subject = "style(format): normalize whitespace",
      },
    },
  },
}
