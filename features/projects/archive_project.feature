Feature: Archive a project
  Project administrators archive a project they no longer use.
  An archived project can still be read, but it can no longer be changed.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the public project "Rocket"
    And Bob is a member of the project "Rocket" with the permission write

  Scenario: An administrator archives the project
    Given I am signed in as Alice
    When I want to archive the project with:
      | project | Rocket |
    And I want to show the project with:
      | project slug | rocket |
    Then the answer contains:
      | title    | Rocket |
      | archived | yes    |

  Scenario: An archived project is shown as archived in the lists
    Given I am signed in as Alice
    When I want to archive the project with:
      | project | Rocket |
    And I want to list my projects
    Then the answer lists:
      | title  | archived |
      | Rocket | yes      |

  Scenario: An archived project can no longer be changed
    Given I am signed in as Alice
    When I want to archive the project with:
      | project | Rocket |
    And Bob wants to create a folder with:
      | parent folder | root of Rocket |
      | name          | Specs          |
    Then it fails because the project is archived

  Scenario: A project is archived only once
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to archive the project with:
      | project | Rocket |
    Then it fails because the project is archived

  Scenario: Members who do not administrate the project cannot archive it
    Given I am signed in as Bob
    When I want to archive the project with:
      | project | Rocket |
    Then it fails because I am not allowed to administrate the project
