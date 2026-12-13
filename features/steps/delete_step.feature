Feature: Delete a step
  People allowed to write in a project delete its steps. The scenarios that use a deleted
  step lose it.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the when step "I open the dashboard"

  Scenario: Deleting a step
    Given I am signed in as Alice
    When I want to delete a step with:
      | step | I am signed in as {username} |
    And I want to list the project steps with:
      | project | Rocket |
    Then the answer lists:
      | parts                |
      | I open the dashboard |

  Scenario: Scenarios lose the steps that are deleted
    Given "root of Rocket" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"
    And I am signed in as Alice
    When I want to delete a step with:
      | step | I am signed in as {username} |
    And I want to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | scenarios        | Signing up |
      | scenarios' steps | nothing    |

  Scenario: Members who may only read cannot delete steps
    Given I am signed in as Bob
    When I want to delete a step with:
      | step | I am signed in as {username} |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to delete a step with:
      | step | I am signed in as {username} |
    Then it fails because the project is archived
