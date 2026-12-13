Feature: Request an assistant authorization
  An assistant asks a person to let it act for them. The person then approves or denies the request.

  Background:
    Given the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And the assistant "Cursor" publishes its metadata at "https://cursor.com/oauth/client.json", redirecting to "http://127.0.0.1:4567/callback"

  Scenario: A registered assistant asks to read and write
    When I want to request an assistant authorization with:
      | assistant             | Claude                                      |
      | redirect uri          | https://claude.ai/callback                  |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
      | scope                 | read write                                  |
      | state                 | xyz                                         |
      | resource              | https://dentest.test/mcp                    |
    Then the answer contains:
      | assistant name | Claude      |
      | redirect host  | claude.ai   |
      | scopes         | read, write |

  Scenario: An assistant described by its metadata document asks to read
    When I want to request an assistant authorization with:
      | client id             | https://cursor.com/oauth/client.json        |
      | redirect uri          | http://127.0.0.1:4567/callback              |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
      | scope                 | read                                        |
    Then the answer contains:
      | assistant name | Cursor    |
      | redirect host  | 127.0.0.1 |
      | scopes         | read      |

  Scenario: An assistant asking for no scope asks to read and write
    When I want to request an assistant authorization with:
      | assistant             | Claude                                      |
      | redirect uri          | https://claude.ai/callback                  |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
    Then the answer contains:
      | scopes | read, write |

  Scenario: The assistant is unknown
    When I want to request an assistant authorization with:
      | client id             | 4d7f3a52-0d6f-4bd6-a0c4-6cbd3f1e1d0e        |
      | redirect uri          | https://claude.ai/callback                  |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
    Then it fails because the assistant does not exist

  Scenario: The metadata document cannot be used
    When I want to request an assistant authorization with:
      | client id             | https://unknown.example/oauth/client.json   |
      | redirect uri          | https://unknown.example/callback            |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
    Then it fails because the assistant metadata is invalid

  Scenario: The assistant cannot be redirected elsewhere
    When I want to request an assistant authorization with:
      | assistant             | Claude                                      |
      | redirect uri          | https://attacker.example/callback           |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
    Then it fails because the redirect uri is invalid

  Scenario: The assistant asks for a token directly
    When I want to request an assistant authorization with:
      | assistant             | Claude                                      |
      | redirect uri          | https://claude.ai/callback                  |
      | response type         | token                                       |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
    Then it fails because the response type is unsupported

  Scenario: The assistant does not challenge its code
    When I want to request an assistant authorization with:
      | assistant     | Claude                     |
      | redirect uri  | https://claude.ai/callback |
      | response type | code                       |
    Then it fails because a code challenge is required

  Scenario: The assistant challenges its code in plain text
    When I want to request an assistant authorization with:
      | assistant             | Claude                                      |
      | redirect uri          | https://claude.ai/callback                  |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | plain                                       |
    Then it fails because a code challenge is required

  Scenario: The assistant asks for a scope Dentest does not grant
    When I want to request an assistant authorization with:
      | assistant             | Claude                                      |
      | redirect uri          | https://claude.ai/callback                  |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
      | scope                 | read admin                                  |
    Then it fails because the scope is unsupported

  Scenario: The assistant asks to use another server
    When I want to request an assistant authorization with:
      | assistant             | Claude                                      |
      | redirect uri          | https://claude.ai/callback                  |
      | response type         | code                                        |
      | code challenge        | E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM |
      | code challenge method | S256                                        |
      | resource              | https://elsewhere.example/mcp               |
    Then it fails because the resource is unsupported
