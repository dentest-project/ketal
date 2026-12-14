Feature: Exchange an assistant authorization code
  The assistant exchanges the code it received for an access token and a refresh token,
  proving with the code verifier that it is the one that asked.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
    And the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And the assistant "Cursor" is registered, redirecting to "https://cursor.com/callback"
    And the assistant "Claude" asked 3 minutes ago to read and write through the request "Connect Claude", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    And Alice approved the request "Connect Claude" 2 minutes ago, which gave the code "magic code"
    And the assistant "Claude" asked 9 minutes ago to read through the request "Earlier request", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    And Alice approved the request "Earlier request" 6 minutes ago, which gave the code "stale code"

  Scenario: Exchanging the code
    When I want to exchange the assistant authorization code with:
      | code          | magic code                                  |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Claude                                      |
      | resource      | https://dentest.test/mcp                    |
    Then the answer contains:
      | access token  | access-token-1 |
      | token type    | Bearer         |
      | expires in    | 3600           |
      | refresh token | secret-1       |
      | scope         | read write     |

  Scenario: A code is exchanged once
    When I want to exchange the assistant authorization code with:
      | code          | magic code                                  |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Claude                                      |
    And I want to exchange the assistant authorization code with:
      | code          | magic code                                  |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Claude                                      |
    Then it fails because the authorization code does not exist

  Scenario: A code is only valid for a few minutes
    When I want to exchange the assistant authorization code with:
      | code          | stale code                                  |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Claude                                      |
    Then it fails because the authorization code is expired

  Scenario: Another assistant cannot use the code
    When I want to exchange the assistant authorization code with:
      | code          | magic code                                  |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Cursor                                      |
    Then it fails because the grant is issued to another assistant

  Scenario: The code is exchanged with the address it was sent to
    When I want to exchange the assistant authorization code with:
      | code          | magic code                                  |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/other-callback            |
      | assistant     | Claude                                      |
    Then it fails because of a redirect uri mismatch

  Scenario: Only the assistant that asked knows the code verifier
    When I want to exchange the assistant authorization code with:
      | code          | magic code                                  |
      | code verifier | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Claude                                      |
    Then it fails because of a code verifier mismatch

  Scenario: The tokens are only for Dentest
    When I want to exchange the assistant authorization code with:
      | code          | magic code                                  |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Claude                                      |
      | resource      | https://elsewhere.example/mcp               |
    Then it fails because the resource is unsupported
