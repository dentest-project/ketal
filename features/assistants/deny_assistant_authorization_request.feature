Feature: Deny an assistant authorization request
  A person refuses to let an assistant act for them. The assistant is sent back with the refusal.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
    And the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And the assistant "Claude" asked 2 minutes ago to read and write through the request "Connect Claude", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    And the assistant "Claude" asked 11 minutes ago to read and write through the request "Forgotten request", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"

  Scenario: Denying the request
    Given I am signed in as Alice
    When I want to deny the assistant authorization request with:
      | request | Connect Claude |
    Then the answer contains:
      | redirect uri | https://claude.ai/callback?error=access_denied&state=xyz&iss=https%3A%2F%2Fdentest.test |

  Scenario: A denied request cannot be approved
    Given I am signed in as Alice
    When I want to deny the assistant authorization request with:
      | request | Connect Claude |
    And I want to approve the assistant authorization request with:
      | request | Connect Claude |
    Then it fails because the assistant authorization request does not exist

  Scenario: An old request no longer needs an answer
    Given I am signed in as Alice
    When I want to deny the assistant authorization request with:
      | request | Forgotten request |
    Then it fails because the assistant authorization request is expired

  Scenario: Only signed in people deny requests
    Given I am not signed in
    When I want to deny the assistant authorization request with:
      | request | Connect Claude |
    Then I am denied access
