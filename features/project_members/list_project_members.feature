Feature: List the members of a project
  Project administrators see the members of their project, with their permissions.
  Members without any permission can read the project.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the public project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write and pull
    And Charlie is a member of the project "Rocket"

  Scenario: An administrator lists the members
    Given I am signed in as Alice
    When I want to list the project members with:
      | project | Rocket |
    Then the answer lists:
      | user    | permissions |
      | Alice   | admin       |
      | Bob     | write, pull |
      | Charlie | read        |

  Scenario: Members who do not administrate the project cannot see its members
    Given I am signed in as Bob
    When I want to list the project members with:
      | project | Rocket |
    Then it fails because I am not allowed to administrate the project

  Scenario: Reading a public project does not show its members
    Given Dave is registered
    And I am signed in as Dave
    When I want to list the project members with:
      | project | Rocket |
    Then it fails because I am not allowed to administrate the project

  Scenario: Administrators of the organization see the members of its projects
    Given Dave is registered
    And Erin is registered
    And Dave created the organization "Acme"
    And Erin is a member of the organization "Acme" with the permission admin
    And Dave created the private project "Launchpad" in the organization "Acme"
    And I am signed in as Erin
    When I want to list the project members with:
      | project | Launchpad |
    Then the answer lists:
      | user | permissions |
      | Dave | admin       |
