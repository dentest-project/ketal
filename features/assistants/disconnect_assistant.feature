Feature: Disconnect an assistant
  A person stops an assistant from acting for them.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And the assistant "Claude" is registered, redirecting to "https://claude.ai/callback"
    And Alice connected the assistant "Claude" to read and write, with the refresh token "alice token"
    And Bob connected the assistant "Claude" to read, with the refresh token "bob token"

  Scenario: Disconnecting an assistant
    Given I am signed in as Alice
    When I want to disconnect the assistant with:
      | connection | Alice's Claude |
    And I want to list my assistants
    Then the answer lists nothing

  Scenario: A disconnected assistant cannot renew its tokens
    Given I am signed in as Alice
    When I want to disconnect the assistant with:
      | connection | Alice's Claude |
    And I want to refresh the assistant tokens with:
      | refresh token | alice token |
      | assistant     | Claude      |
    Then it fails because the refresh token does not exist

  Scenario: Someone else's assistant cannot be disconnected
    Given I am signed in as Alice
    When I want to disconnect the assistant with:
      | connection | Bob's Claude |
    Then it fails because the assistant connection does not exist

  Scenario: Only signed in people disconnect assistants
    Given I am not signed in
    When I want to disconnect the assistant with:
      | connection | Alice's Claude |
    Then I am denied access
