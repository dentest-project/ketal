Feature: List the steps of a project
  People allowed to write in a project see the steps they can use to write its scenarios,
  the given steps first, then the when steps, then the then steps, each sorted by sentence.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the public project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the then step "I see {message}"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the when step "I open the dashboard"
    And the project "Rocket" has the given step "an account exists"

  Scenario: The steps are listed by type, then by sentence
    Given I am signed in as Alice
    When I want to list the project steps with:
      | project | Rocket |
    Then the answer lists:
      | type  | parts                       |
      | given | an account exists           |
      | given | I am signed in as, username |
      | when  | I open the dashboard        |
      | then  | I see, message              |

  Scenario: Projects without steps
    Given Alice created the public project "Shuttle"
    And I am signed in as Alice
    When I want to list the project steps with:
      | project | Shuttle |
    Then the answer lists nothing

  Scenario: Members who may only read cannot list the steps
    Given I am signed in as Bob
    When I want to list the project steps with:
      | project | Rocket |
    Then it fails because I am not allowed to write in the project

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to list the project steps with:
      | project | Rocket |
    Then I am denied access
