Feature: Add a user to a project
  Project administrators add people to their project, without any permission at first.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the private project "Rocket"
    And Charlie is a member of the project "Rocket" with the permissions write and pull

  Scenario: An administrator adds someone
    Given I am signed in as Alice
    When I want to add a user to the project with:
      | project | Rocket |
      | user    | Bob    |
    Then the answer contains:
      | project     | Rocket  |
      | user        | Bob     |
      | permissions | nothing |

  Scenario: The new member can read the project
    Given I am signed in as Alice
    When I want to add a user to the project with:
      | project | Rocket |
      | user    | Bob    |
    And Bob wants to show the project with:
      | project slug | rocket |
    Then the answer contains:
      | permissions | read |

  Scenario: The user is already a member
    Given I am signed in as Alice
    When I want to add a user to the project with:
      | project | Rocket  |
      | user    | Charlie |
    Then it fails because the user is already part of the project

  Scenario: Members who do not administrate the project cannot add anyone
    Given I am signed in as Charlie
    When I want to add a user to the project with:
      | project | Rocket |
      | user    | Bob    |
    Then it fails because I am not allowed to administrate the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to add a user to the project with:
      | project | Rocket |
      | user    | Bob    |
    Then it fails because the project is archived
