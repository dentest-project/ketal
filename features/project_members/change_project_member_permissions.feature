Feature: Change the permissions of a project member
  Project administrators decide what each member may do: administrate the project,
  write in it, pull its features or only read it.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket"

  Scenario: An administrator gives permissions to a member
    Given I am signed in as Alice
    When I want to change the project member permissions with:
      | project     | Rocket         |
      | user        | Bob            |
      | permissions | write and pull |
    Then the answer contains:
      | user        | Bob         |
      | permissions | write, pull |

  Scenario: A member allowed to write can create folders
    Given I am signed in as Alice
    When I want to change the project member permissions with:
      | project     | Rocket |
      | user        | Bob    |
      | permissions | write  |
    And Bob wants to create a folder with:
      | parent folder | root of Rocket |
      | name          | Specs          |
    Then it succeeds

  Scenario: Only members can have permissions
    Given I am signed in as Alice
    When I want to change the project member permissions with:
      | project     | Rocket  |
      | user        | Charlie |
      | permissions | read    |
    Then it fails because the user is not part of the project

  Scenario: Members who do not administrate the project cannot change permissions
    Given I am signed in as Bob
    When I want to change the project member permissions with:
      | project     | Rocket |
      | user        | Bob    |
      | permissions | admin  |
    Then it fails because I am not allowed to administrate the project

  Scenario: The last administrator cannot give up administrating the project
    Given I am signed in as Alice
    When I want to change the project member permissions with:
      | project     | Rocket |
      | user        | Alice  |
      | permissions | write  |
    Then it fails because the project needs an administrator

  Scenario: An administrator gives up administrating the project once another member administrates it
    Given I am signed in as Alice
    When I want to change the project member permissions with:
      | project     | Rocket |
      | user        | Bob    |
      | permissions | admin  |
    And I want to change the project member permissions with:
      | project     | Rocket |
      | user        | Alice  |
      | permissions | write  |
    Then it succeeds

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to change the project member permissions with:
      | project     | Rocket         |
      | user        | Bob            |
      | permissions | write and pull |
    Then it fails because the project is archived

  Scenario: The last administrator gives up administrating a project whose organization has an administrator
    Given Charlie created the organization "Acme"
    And Alice created the private project "Launchpad" in the organization "Acme"
    And I am signed in as Alice
    When I want to change the project member permissions with:
      | project     | Launchpad |
      | user        | Alice     |
      | permissions | write     |
    Then the answer contains:
      | user        | Alice |
      | permissions | write |
