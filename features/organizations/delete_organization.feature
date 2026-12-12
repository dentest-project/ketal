Feature: Delete an organization
  Organization administrators delete their organization with all of its projects.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Alice created the private project "Rocket" in the organization "Acme"
    And Bob is a member of the organization "Acme" with the permissions project create and project write

  Scenario: An administrator deletes the organization
    Given I am signed in as Alice
    When I want to delete the organization with:
      | organization | Acme |
    And I want to list my organizations
    Then the answer lists nothing

  Scenario: The projects of the organization are deleted with it
    Given I am signed in as Alice
    When I want to delete the organization with:
      | organization | Acme |
    And I want to show the project with:
      | project slug      | rocket |
      | organization slug | acme   |
    Then it fails because the project does not exist

  Scenario: Members who do not administrate the organization cannot delete it
    Given I am signed in as Bob
    When I want to delete the organization with:
      | organization | Acme |
    Then it fails because I am not allowed to administrate the organization
