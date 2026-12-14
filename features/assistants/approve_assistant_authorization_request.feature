Feature: Approve an assistant authorization request
  A person lets an assistant act for them. The assistant is sent back with a code to exchange for its tokens.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
    And the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And the assistant "Claude" asked 2 minutes ago to read and write through the request "Connect Claude", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    And the assistant "Claude" asked 11 minutes ago to read and write through the request "Forgotten request", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"

  Scenario: Approving the request
    Given I am signed in as Alice
    When I want to approve the assistant authorization request with:
      | request | Connect Claude |
    Then the answer contains:
      | redirect uri | https://claude.ai/callback?code=secret-1&state=xyz&iss=https%3A%2F%2Fdentest.test |

  Scenario: The code lets the assistant act for the person who approved
    Given I am signed in as Alice
    When I want to approve the assistant authorization request with:
      | request | Connect Claude |
    And I want to exchange the assistant authorization code with:
      | code          | secret-1                                    |
      | code verifier | dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk |
      | redirect uri  | https://claude.ai/callback                  |
      | assistant     | Claude                                      |
    And I want to list my assistants
    Then the answer lists:
      | assistant name | scopes      |
      | Claude         | read, write |

  Scenario: A request is approved once
    Given I am signed in as Alice
    When I want to approve the assistant authorization request with:
      | request | Connect Claude |
    And I want to approve the assistant authorization request with:
      | request | Connect Claude |
    Then it fails because the assistant authorization request does not exist

  Scenario: An old request can no longer be approved
    Given I am signed in as Alice
    When I want to approve the assistant authorization request with:
      | request | Forgotten request |
    Then it fails because the assistant authorization request is expired

  Scenario: Only signed in people approve requests
    Given I am not signed in
    When I want to approve the assistant authorization request with:
      | request | Connect Claude |
    Then I am denied access
