Feature: Revoke an access token
  A person revokes an access token so that it can no longer be used.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice has the access token "dentest_pat_alice" named "Continuous integration", to read and write
    And Bob has the access token "dentest_pat_bob" named "Bob's agent", to read

  Scenario: Revoking an access token
    Given I am signed in as Alice
    When I want to revoke the access token with:
      | access token | Continuous integration |
    And I want to list my access tokens
    Then the answer lists nothing

  Scenario: A revoked token can no longer be used
    Given I am signed in as Alice
    When I want to revoke the access token with:
      | access token | Continuous integration |
    And an agent uses the access token "dentest_pat_alice" to list my projects
    Then they are denied access

  Scenario: Someone else's access token cannot be revoked
    Given I am signed in as Alice
    When I want to revoke the access token with:
      | access token | Bob's agent |
    Then it fails because the access token does not exist

  Scenario: Only signed in people revoke access tokens
    Given I am not signed in
    When I want to revoke the access token with:
      | access token | Continuous integration |
    Then I am denied access
