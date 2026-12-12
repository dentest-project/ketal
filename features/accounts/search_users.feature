Feature: Search users
  Signed in people find other people by a part of their username, whatever its case.

  Background:
    Given these people are registered:
      | username  |
      | Alice     |
      | Alicia    |
      | Bob       |
      | Malicious |
    And I am signed in as Bob

  Scenario: Searching a part of the username
    When I want to search users with:
      | search | ALI |
    Then the answer lists:
      | username  |
      | Alice     |
      | Alicia    |
      | Malicious |

  Scenario: An empty search finds nobody
    When I want to search users with:
      | search | nothing |
    Then the answer lists nothing

  Scenario: Nobody matches
    When I want to search users with:
      | search | zorro |
    Then the answer lists nothing

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to search users with:
      | search | ali |
    Then I am denied access
