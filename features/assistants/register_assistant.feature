Feature: Register an assistant
  An assistant registers itself before asking people to let it act for them.
  Only assistants that keep no secret are accepted.

  Scenario: Registering an assistant
    When I want to register an assistant with:
      | client name   | Claude                     |
      | redirect uris | https://claude.ai/callback |
    Then the answer contains:
      | client name   | Claude                     |
      | redirect uris | https://claude.ai/callback |

  Scenario: An assistant running on the computer is redirected locally
    When I want to register an assistant with:
      | client name   | Claude Code                     |
      | redirect uris | http://127.0.0.1:33418/callback |
    Then it succeeds

  Scenario: An assistant cannot be redirected to an insecure address
    When I want to register an assistant with:
      | client name   | Claude                    |
      | redirect uris | http://claude.ai/callback |
    Then it fails because the redirect uri is invalid

  Scenario: An assistant cannot be redirected to a fragment
    When I want to register an assistant with:
      | client name   | Claude                            |
      | redirect uris | https://claude.ai/callback#tokens |
    Then it fails because the redirect uri is invalid

  Scenario: An assistant keeping a secret is not accepted
    When I want to register an assistant with:
      | client name                 | Claude                     |
      | redirect uris               | https://claude.ai/callback |
      | token endpoint auth method  | client_secret_basic        |
    Then it fails because the assistant authentication is unsupported

  Scenario: An assistant needs a name
    When I want to register an assistant with:
      | client name   | nothing                    |
      | redirect uris | https://claude.ai/callback |
    Then it fails because the params are invalid
