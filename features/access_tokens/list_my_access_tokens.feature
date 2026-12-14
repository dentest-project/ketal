Feature: List my access tokens
  A person sees the access tokens that let agents use Dentest for them.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice has the access token "dentest_pat_alice" named "Continuous integration", to read
    And Alice has the access token "dentest_pat_alice_writer" named "Writing agent", to read and write, without expiry
    And Bob has the access token "dentest_pat_bob" named "Bob's agent", to read and write

  Scenario: Listing my access tokens
    Given I am signed in as Alice
    When I want to list my access tokens
    Then the answer lists:
      | name                   | scopes      | last used at |
      | Continuous integration | read        | nothing      |
      | Writing agent          | read, write | nothing      |
    And the answer shows no token

  Scenario: The list tells when each token expires
    Given I am signed in as Alice
    When I want to list my access tokens
    Then the access token "Continuous integration" expires in 90 days
    And the access token "Writing agent" never expires

  Scenario: Expired tokens stay listed
    Given Alice has the access token "dentest_pat_old" named "Old agent", to read, that expired 5 minutes ago
    And I am signed in as Alice
    When I want to list my access tokens
    Then the access token "Old agent" is expired

  Scenario: Someone without access tokens
    Given Carol is registered
    And I am signed in as Carol
    When I want to list my access tokens
    Then the answer lists nothing

  Scenario: Only signed in people list their access tokens
    Given I am not signed in
    When I want to list my access tokens
    Then I am denied access
