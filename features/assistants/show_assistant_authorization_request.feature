Feature: Show an assistant authorization request
  A person sees which assistant asks to act for them, where it will be sent back and what it may do.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
    And the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And the assistant "Claude" asked 2 minutes ago to read through the request "Connect Claude", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    And the assistant "Claude" asked 11 minutes ago to read and write through the request "Forgotten request", with the state "xyz" and the code challenge "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"

  Scenario: Showing the request
    Given I am signed in as Alice
    When I want to show the assistant authorization request with:
      | request | Connect Claude |
    Then the answer contains:
      | assistant id   | Claude    |
      | assistant name | Claude    |
      | redirect host  | claude.ai |
      | scopes         | read      |

  Scenario: An old request no longer awaits approval
    Given I am signed in as Alice
    When I want to show the assistant authorization request with:
      | request | Forgotten request |
    Then it fails because the assistant authorization request is expired

  Scenario: Only signed in people see requests
    Given I am not signed in
    When I want to show the assistant authorization request with:
      | request | Connect Claude |
    Then I am denied access
