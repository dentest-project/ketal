Feature: Move a folder
  People allowed to write in a project move its folders, with everything they contain, into
  another folder of the same project. The root folder stays where it is, and a folder cannot
  be moved into itself or into one of its sub-folders.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Alice created the private project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "root of Rocket" contains the folder "Archive"
    And "Specs" contains the folder "Billing"
    And "Archive" contains the folder "Old Specs"
    And "root of Shuttle" contains the folder "Docs"

  Scenario: Moving a folder into another one
    Given I am signed in as Alice
    When I want to move the folder with:
      | folder        | Billing |
      | parent folder | Archive |
    And I want to show the folder with:
      | folder | Archive |
    Then the answer contains:
      | sub folders | Billing, Old Specs |

  Scenario: The root folder cannot be moved
    Given I am signed in as Alice
    When I want to move the folder with:
      | folder        | root of Rocket |
      | parent folder | Specs          |
    Then it fails because the root folder cannot be changed

  Scenario: A folder cannot be moved into itself
    Given I am signed in as Alice
    When I want to move the folder with:
      | folder        | Specs |
      | parent folder | Specs |
    Then it fails because the folder cannot be moved into itself

  Scenario: A folder cannot be moved into one of its sub-folders
    Given I am signed in as Alice
    When I want to move the folder with:
      | folder        | Specs   |
      | parent folder | Billing |
    Then it fails because the folder cannot be moved into itself

  Scenario: A folder cannot be moved to another project
    Given I am signed in as Alice
    When I want to move the folder with:
      | folder        | Specs |
      | parent folder | Docs  |
    Then it fails because the folder cannot be moved to another project

  Scenario: The new parent already has a folder with the same name
    Given "Archive" contains the folder "billing"
    And I am signed in as Alice
    When I want to move the folder with:
      | folder        | Billing |
      | parent folder | Archive |
    Then it fails because the folder already exists

  Scenario: Members who may only read cannot move folders
    Given I am signed in as Bob
    When I want to move the folder with:
      | folder        | Billing |
      | parent folder | Archive |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to move the folder with:
      | folder        | Billing |
      | parent folder | Archive |
    Then it fails because the project is archived
