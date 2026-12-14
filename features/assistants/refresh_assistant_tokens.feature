Feature: Refresh assistant tokens
  An assistant renews its tokens with its refresh token, which is replaced each time.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
    And the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And the assistant "Cursor" is registered, redirecting to "https://cursor.com/callback"
    And Alice connected the assistant "Claude" to read, with the refresh token "fresh token"
    And Alice connected the assistant "Cursor" to read and write, with the refresh token "old token" that expired 5 minutes ago

  Scenario: Renewing the tokens
    When I want to refresh the assistant tokens with:
      | refresh token | fresh token              |
      | assistant     | Claude                   |
      | resource      | https://dentest.test/mcp |
    Then the answer contains:
      | access token  | access-token-1 |
      | token type    | Bearer         |
      | refresh token | secret-1       |
      | scope         | read           |

  Scenario: A refresh token is used once
    When I want to refresh the assistant tokens with:
      | refresh token | fresh token |
      | assistant     | Claude      |
    And I want to refresh the assistant tokens with:
      | refresh token | fresh token |
      | assistant     | Claude      |
    Then it fails because the refresh token does not exist

  Scenario: The new refresh token renews the tokens again
    When I want to refresh the assistant tokens with:
      | refresh token | fresh token |
      | assistant     | Claude      |
    And I want to refresh the assistant tokens with:
      | refresh token | secret-1 |
      | assistant     | Claude   |
    Then the answer contains:
      | refresh token | secret-2 |

  Scenario: A refresh token expires
    When I want to refresh the assistant tokens with:
      | refresh token | old token |
      | assistant     | Cursor    |
    Then it fails because the refresh token is expired

  Scenario: Another assistant cannot use the refresh token
    When I want to refresh the assistant tokens with:
      | refresh token | fresh token |
      | assistant     | Cursor      |
    Then it fails because the grant is issued to another assistant

  Scenario: The tokens are only for Dentest
    When I want to refresh the assistant tokens with:
      | refresh token | fresh token                   |
      | assistant     | Claude                        |
      | resource      | https://elsewhere.example/mcp |
    Then it fails because the resource is unsupported
