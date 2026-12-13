Feature: List my assistants
  A person sees the assistants allowed to act for them.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And the assistant "Cursor" is registered, redirecting to "https://cursor.com/callback"
    And Alice connected the assistant "Claude" to read, with the refresh token "alice token"
    And Bob connected the assistant "Cursor" to read and write, with the refresh token "bob token"

  Scenario: Listing my assistants
    Given I am signed in as Alice
    When I want to list my assistants
    Then the answer lists:
      | id             | assistant id | assistant name | scopes |
      | Alice's Claude | Claude       | Claude         | read   |

  Scenario: Someone without assistants
    Given Carol is registered
    And I am signed in as Carol
    When I want to list my assistants
    Then the answer lists nothing

  Scenario: Only signed in people list their assistants
    Given I am not signed in
    When I want to list my assistants
    Then I am denied access
